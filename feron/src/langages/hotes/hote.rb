# Hôte Ruby de Feron : bibliothèques de Ruby et gems.
SORTIE = $stdout.dup.tap { |s| s.binmode; s.sync = true }
$stdin.binmode
class FeronRefus < StandardError
  attr_reader :genre
  def initialize(genre, message) = (@genre = genre; super(message))
end
class FeronErreur < StandardError
  attr_reader :rang
  def initialize(message, rang) = (@rang = rang; super(message))
end

module Feron
  LANGAGE = Object.new
  Lecteur = Struct.new(:suite)
  Biblio = Struct.new(:nom, :constantes)
  @objets, @numeros, @suivant, @fonctions, @pretees = {}, {}.compare_by_identity, 1, {}, {}.compare_by_identity

  class << self
    def envoyer(t) = SORTIE.write("\x01F#{t}\n")
    def mot(t) = "s#{[t.to_s.encode('UTF-8', invalid: :replace, undef: :replace)].pack('m0')};"

    def garder(o)
      n = @numeros[o]
      unless n
        n = @numeros[o] = @suivant
        @suivant += 1
        @objets[n] = [o, 0]
      end
      @objets[n][1] += 1
      n
    end

    def rendre(n)
      place = @objets[n] or return
      place[1] -= 1
      return if place[1] > 0
      @objets.delete(n)
      @numeros.delete(place[0])
    end

    def genre(o)
      case o
      when LANGAGE, Biblio then 'module'
      when Class then 'classe'
      when Module then 'module'
      when Proc, Method then 'fonction'
      else o.class.name || 'Object'
      end
    end

    def coder(v, niveau = 0)
      raise FeronRefus.new('type', 'cette valeur est trop profonde') if niveau > 150
      case v
      when nil then 'n'
      when true then 't'
      when false then 'f'
      when Integer then "i#{v};"
      when Float then "d#{v};"
      when String then mot(v)
      when Symbol then mot(v)
      when Array then "l#{v.size};" + v.map { |x| coder(x, niveau + 1) }.join
      when Hash then "m#{v.size};" + v.map { |c, x| coder(c, niveau + 1) + coder(x, niveau + 1) }.join
      else
        return "e#{v.to_s('F')};" if v.class.name == 'BigDecimal' && v.finite?
        return "c#{@pretees[v]};" if @pretees.key?(v)
        "o#{garder(v)};" + mot(genre(v))[1..]
      end
    end

    def decoder(t)
      i = 0
      champ = lambda { f = t.index(';', i); c = t[i...f]; i = f + 1; c }
      valeur = lambda do
        g = t[i]
        i += 1
        case g
        when 'n' then nil
        when 't' then true
        when 'f' then false
        when 'i' then champ.call.to_i
        when 'd'
          c = champ.call
          { 'NaN' => Float::NAN, 'Infinity' => Float::INFINITY, '-Infinity' => -Float::INFINITY }[c] || c.to_f
        when 'e' then require('bigdecimal'); BigDecimal(champ.call)
        when 's' then champ.call.unpack1('m0').force_encoding('UTF-8')
        when 'l' then Array.new(champ.call.to_i) { valeur.call }
        when 'm' then champ.call.to_i.times.to_h { c = valeur.call; [c, valeur.call] }
        when 'r' then n = champ.call.to_i; n.zero? ? LANGAGE : @objets[n][0]
        when 'c' then fonction(champ.call.to_i)
        else raise 'message illisible'
        end
      end
      valeur.call
    end

    def fonction(n)
      @fonctions[n] ||= begin
        f = proc { |*v| appel(n, v) }
        @pretees[f] = n
        f
      end
    end

    def lire
      t = $stdin.gets or exit!(0)
      decoder(t.chomp)
    end

    def appel(n, v)
      envoyer("l3;#{mot('appel')}c#{n};#{coder(v)}")
      loop do
        m = lire
        return m[1] if m[0] == 'rendu'
        raise FeronErreur.new(m[1], m[2]) if m[0] == 'faute'
        envoyer(repondre(m))
      end
    end

    def repondre(m)
      quoi, rendus, *v = m
      rendus.each { |n| rendre(n) }
      "l2;#{mot('rendu')}#{coder(traiter(quoi, v))}"
    rescue SystemExit
      exit!(0)
    rescue FeronErreur => e
      "l5;#{mot('faute')}#{mot('')}#{mot(e.message)}i#{e.rang};n"
    rescue FeronRefus => e
      "l5;#{mot('faute')}#{mot(e.genre)}#{mot(e.message)}nn"
    rescue Exception => e
      "l5;#{mot('faute')}#{mot(e.class.name)}#{mot(e.message)}n#{coder(e)}"
    end

    # `json` ouvre JSON, `active_support` ouvre ActiveSupport.
    def charger(nom)
      return Object.const_get(nom.tr('.', ':').gsub(':', '::')) if nom =~ /\A[A-Z]/
      avant = Object.constants
      begin
        require nom
      rescue LoadError => e
        raise unless e.path.nil? || e.path == nom
        raise FeronRefus.new('import', "la bibliothèque Ruby « #{nom} » est introuvable ; installez-la avec « feron installer gem:#{nom} »")
      end
      simple = ->(t) { t.to_s.downcase.delete('^a-z0-9') }
      trouve = Object.constants.find { |c| simple.(c) == simple.(nom) }
      trouve ||= Object.constants.find { |c| simple.(c) == simple.(nom.split(%r{[/-]}).last) }
      trouve ? Object.const_get(trouve) : Biblio.new(nom, Object.constants - avant)
    rescue NameError => e
      raise if e.is_a?(NoMethodError)
      raise FeronRefus.new('import', "Ruby ne connaît pas « #{nom} »")
    end

    def attribut(o, nom)
      if o.equal?(LANGAGE) || o.is_a?(Biblio)
        return method(:charger) if nom == 'charger' && o.equal?(LANGAGE)
        return Object.const_get(nom) if nom =~ /\A[A-Z]/ && Object.const_defined?(nom)
        return Kernel.method(nom) if Kernel.respond_to?(nom, true)
      elsif o.is_a?(Module) && nom =~ /\A[A-Z]/ && o.const_defined?(nom)
        return o.const_get(nom)
      elsif o.respond_to?(nom)
        # Sans valeur à donner, un nom de Ruby se lit ; sinon il s'appelle.
        m = (o.method(nom) rescue nil)
        return m.nil? || [0, -1].include?(m.arity) ? o.public_send(nom) : m
      end
      raise FeronRefus.new('attribut', "un objet #{genre(o)} de Ruby n'a pas « #{nom} »")
    end

    # Une fonction de Feron donnée en dernier sert de bloc.
    def envoi(o, nom, v, nommes)
      nommes = nommes.transform_keys(&:to_sym)
      bloc = v.last.is_a?(Proc) && @pretees.key?(v.last) ? v.pop : nil
      o.public_send(nom, *v, **nommes, &bloc)
    end

    def appeler(f, v, nommes)
      return envoi(f, :new, v, nommes) if f.is_a?(Class)
      raise FeronRefus.new('type', "un objet #{genre(f)} de Ruby ne s'appelle pas") unless f.respond_to?(:call)
      envoi(f, :call, v, nommes)
    end

    def traiter(quoi, v)
      case quoi
      when 'bonjour' then RUBY_VERSION
      when 'charger' then charger(v[0])
      when 'depuis'
        return attribut(charger(v[0].tr('.', '/')), v[1]) unless v[0].empty?
        v[1] =~ /\A[A-Z]/ || !Kernel.respond_to?(v[1], true) ? charger(v[1]) : Kernel.method(v[1])
      when 'attribut' then attribut(v[0], v[1])
      when 'changer' then v[0].public_send("#{v[1]}=", v[2]); nil
      when 'retirer' then raise FeronRefus.new('attribut', "Ruby ne retire pas d'attribut")
      when 'appeler' then appeler(v[0], v[1], v[2])
      when 'methode'
        o, nom, valeurs, nommes = v
        if o.equal?(LANGAGE) || o.is_a?(Biblio) || (nom =~ /\A[A-Z]/ && !o.respond_to?(nom))
          appeler(attribut(o, nom), valeurs, nommes)
        else
          # Un objet peut répondre à une méthode sans l'annoncer.
          begin
            envoi(o, nom, valeurs, nommes)
          rescue NoMethodError => e
            raise unless e.name.to_s == nom && e.receiver.equal?(o)
            raise FeronRefus.new('attribut', "un objet #{genre(o)} de Ruby n'a pas « #{nom} »")
          end
        end
      when 'element' then v[0][v[1]]
      when 'changer_element' then v[0][v[1]] = v[2]; nil
      when 'retirer_element' then v[0].is_a?(Array) ? v[0].delete_at(v[1]) : v[0].delete(v[1]); nil
      when 'calculer'
        op = v[0] == '//' ? 'div' : v[0]
        raise FeronRefus.new('type', "« #{v[0]} » ne s'emploie pas avec cet objet de Ruby") unless v[1].respond_to?(op)
        v[1].public_send(op, v[2])
      when 'comparer' then v[0] == 'dans' ? v[2].include?(v[1]) : v[1].public_send(v[0], v[2])
      when 'vrai' then v[0].respond_to?(:empty?) ? !v[0].empty? : true
      when 'texte'
        o = v[0]
        next_texte(o)
      when 'longueur'
        raise FeronRefus.new('type', "un objet #{genre(v[0])} de Ruby n'a pas de longueur") unless v[0].respond_to?(:size)
        v[0].size
      when 'paires' then v[0].to_h
      when 'est_un' then v[1].is_a?(Module) && v[0].is_a?(v[1])
      when 'iterer'
        raise FeronRefus.new('type', "un objet #{genre(v[0])} de Ruby ne se parcourt pas") unless v[0].respond_to?(:each)
        Lecteur.new(v[0].each_entry)
      when 'suivant'
        begin
          [v[0].suite.next]
        rescue StopIteration
          []
        end
      when 'attendre'
        raise FeronRefus.new('type', "cet objet de Ruby ne s'attend pas") unless v[0].respond_to?(:value)
        v[0].value
      when 'fermer' then v[0].close if v[0].respond_to?(:close); nil
      else raise "demande inconnue : #{quoi}"
      end
    end

    def next_texte(o)
      return '<Ruby>' if o.equal?(LANGAGE)
      return "<bibliothèque #{o.nom} de Ruby>" if o.is_a?(Biblio)
      return "<#{genre(o)} #{o.name} de Ruby>" if o.is_a?(Module) || o.is_a?(Method)
      return "#{o.class.name} : #{o.message}" if o.is_a?(Exception)
      o.to_s
    end
  end
end

# Ce que le programme écrit passe par Feron, dans l'ordre.
class FeronSortie < IO
  def initialize = super(SORTIE.fileno, 'w', autoclose: false)
  def write(*t) = (t.each { |x| Feron.envoyer("l2;#{Feron.mot('ecrit')}#{Feron.mot(x)}") }; t.sum { |x| x.to_s.bytesize })
  def print(*t) = (write(*t); nil)
  def <<(t) = (write(t); self)
  def printf(f, *v) = (write(format(f, *v)); nil)
  def puts(*t) = (write(t.empty? ? "\n" : t.flatten.map { |x| x.to_s.end_with?("\n") ? x.to_s : "#{x}\n" }.join); nil)
  def flush = self
end
$stdout = FeronSortie.new

dossier = ENV['FERON_RACINE'] || Dir.pwd
loop do
  gems = File.join(dossier, 'bibliotheques', 'ruby')
  if File.directory?(gems)
    Gem.use_paths(Gem.dir, [gems, *Gem.path])
    break
  end
  break if dossier == File.dirname(dossier)
  dossier = File.dirname(dossier)
end
loop { Feron.envoyer(Feron.repondre(Feron.lire)) }
