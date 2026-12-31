// Hôte C# de Feron : charge des classes .NET et répond aux demandes, une par
// ligne. Voir protocole.rs. Écrit pour C# 5, que tout Windows sait compiler.
using System;
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Linq.Expressions;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;

public class FeronRefus : Exception {
    public string Quoi;
    public FeronRefus(string quoi, string message) : base(message) { Quoi = quoi; }
}
public class FeronFaute : Exception {
    public int Numero;
    public FeronFaute(string message, int numero) : base(message) { Numero = numero; }
}
public class FeronFonction {
    public int Numero;
    public object Appeler(object[] valeurs) { return Hote.Rappeler(this, valeurs); }
}
// Méthodes du même nom, liées à un objet ou à leur classe.
public class FeronMethode { public object Soi; public Type Classe; public string Nom; }
public class FeronLangage { }
public class FeronCharger { }
public class FeronLecteur { public IEnumerator Suite; }

public class FeronSortie : TextWriter {
    public override Encoding Encoding { get { return Encoding.UTF8; } }
    public override void Write(char c) { Write(c.ToString()); }
    public override void Write(char[] b, int i, int n) { Write(new string(b, i, n)); }
    public override void Write(string t) { if (!string.IsNullOrEmpty(t)) Hote.Envoyer("l2;" + Hote.Mot("ecrit") + Hote.Mot(t.Replace("\r\n", "\n"))); }
    public override void WriteLine(string t) { Write(t + "\n"); }
    public override void WriteLine() { Write("\n"); }
}

public static class Hote {
    const BindingFlags Public = BindingFlags.Public | BindingFlags.FlattenHierarchy;
    static readonly CultureInfo Neutre = CultureInfo.InvariantCulture;
    static readonly FeronLangage Langage = new FeronLangage();
    static Stream entree, sortie;
    static readonly object verrou = new object();
    static int enCours;

    // --- Messages ---
    static readonly byte[] tampon = new byte[65536];
    static int debut, fin;
    static string LireLigne() {
        var ligne = new StringBuilder();
        for (;;) {
            while (debut < fin) {
                byte o = tampon[debut++];
                if (o == 10) return ligne.ToString();
                ligne.Append((char)o);
            }
            debut = 0;
            fin = entree.Read(tampon, 0, tampon.Length);
            if (fin <= 0) Environment.Exit(0);
        }
    }
    public static void Envoyer(string texte) {
        var octets = Encoding.ASCII.GetBytes("\x01" + "F" + texte + "\n");
        lock (verrou) { sortie.Write(octets, 0, octets.Length); sortie.Flush(); }
    }
    public static string Mot(string t) { return "s" + Convert.ToBase64String(Encoding.UTF8.GetBytes(t ?? "")) + ";"; }

    // --- Objets gardés pour Feron ---
    class Identite : IEqualityComparer<object> {
        bool IEqualityComparer<object>.Equals(object a, object b) { return ReferenceEquals(a, b); }
        int IEqualityComparer<object>.GetHashCode(object o) { return RuntimeHelpers.GetHashCode(o); }
    }
    class Place { public object Objet; public int Combien; }
    static readonly Dictionary<long, Place> objets = new Dictionary<long, Place>();
    static readonly Dictionary<object, long> numeros = new Dictionary<object, long>(new Identite());
    static readonly Dictionary<int, FeronFonction> fonctions = new Dictionary<int, FeronFonction>();
    static readonly ConditionalWeakTable<Delegate, FeronFonction> pretees = new ConditionalWeakTable<Delegate, FeronFonction>();
    static long suivant = 1;
    static string Garder(object o) {
        long n;
        if (!numeros.TryGetValue(o, out n)) { n = suivant++; numeros[o] = n; objets[n] = new Place { Objet = o }; }
        objets[n].Combien++;
        return "o" + n + ";" + Mot(Genre(o)).Substring(1);
    }
    static void Rendre(long n) {
        Place p;
        if (objets.TryGetValue(n, out p) && --p.Combien <= 0) { objets.Remove(n); numeros.Remove(p.Objet); }
    }
    static string Court(Type t) { return t.IsArray ? Court(t.GetElementType()) + "[]" : t.Name.Split('`')[0]; }
    static string Genre(object o) {
        if (o is Type) return "classe";
        if (o is FeronMethode || o is FeronCharger || o is Delegate) return "fonction";
        return Court(o.GetType());
    }
    static bool Simple(object v) {
        if (v == null || v is string || v is char || v is decimal || v.GetType().IsPrimitive) return true;
        var t = v as Array;
        return t != null && t.Rank == 1 && t.Cast<object>().All(Simple);
    }
    static string Coder(object v) {
        if (v == null || v is DBNull) return "n";
        if (v is bool) return (bool)v ? "t" : "f";
        if (v is string) return Mot((string)v);
        if (v is char) return Mot(v.ToString());
        if (v is decimal) return "e" + ((decimal)v).ToString(Neutre) + ";";
        if (v is double || v is float) {
            double d = v is float ? double.Parse(((float)v).ToString("R", Neutre), Neutre) : (double)v;
            if (double.IsNaN(d)) return "dNaN;";
            if (double.IsInfinity(d)) return d > 0 ? "dInfinity;" : "d-Infinity;";
            return "d" + d.ToString("R", Neutre) + ";";
        }
        if (v is IntPtr || v is UIntPtr) return Garder(v);
        if (v.GetType().IsPrimitive) return "i" + Convert.ToString(v, Neutre) + ";";
        if (v is FeronFonction) return "c" + ((FeronFonction)v).Numero + ";";
        var delegue = v as Delegate;
        FeronFonction pretee;
        if (delegue != null && pretees.TryGetValue(delegue, out pretee)) return "c" + pretee.Numero + ";";
        // Un tableau de données se copie ; une collection reste ici.
        if (Simple(v)) {
            var t = (Array)v;
            return "l" + t.Length + ";" + string.Concat(t.Cast<object>().Select(Coder));
        }
        return Garder(v);
    }
    class Lecture {
        readonly string ligne; int i;
        public Lecture(string l) { ligne = l; }
        string Champ() { int f = ligne.IndexOf(';', i); var c = ligne.Substring(i, f - i); i = f + 1; return c; }
        public object Valeur() {
            switch (ligne[i++]) {
                case 'n': return null;
                case 't': return true;
                case 'f': return false;
                case 'i': {
                    var c = Champ(); long n; ulong u;
                    if (long.TryParse(c, NumberStyles.AllowLeadingSign, Neutre, out n)) return n;
                    if (ulong.TryParse(c, NumberStyles.None, Neutre, out u)) return u;
                    throw new FeronRefus("type", "cet entier est trop grand pour C#");
                }
                case 'd': {
                    var c = Champ();
                    if (c == "NaN") return double.NaN;
                    if (c.EndsWith("Infinity")) return c[0] == '-' ? double.NegativeInfinity : double.PositiveInfinity;
                    return double.Parse(c, Neutre);
                }
                case 'e': return decimal.Parse(Champ(), NumberStyles.Number, Neutre);
                case 's': return Encoding.UTF8.GetString(Convert.FromBase64String(Champ()));
                case 'l': { int n = int.Parse(Champ()); var l = new List<object>(n); while (n-- > 0) l.Add(Valeur()); return l; }
                case 'm': {
                    int n = int.Parse(Champ()); var d = new Dictionary<object, object>();
                    while (n-- > 0) {
                        var c = Valeur();
                        if (c == null) throw new FeronRefus("type", "« rien » ne peut pas être une clé en C#");
                        d[c] = Valeur();
                    }
                    return d;
                }
                case 'r': { long n = long.Parse(Champ()); return n == 0 ? Langage : objets[n].Objet; }
                case 'c': {
                    int n = int.Parse(Champ()); FeronFonction f;
                    if (!fonctions.TryGetValue(n, out f)) fonctions[n] = f = new FeronFonction { Numero = n };
                    return f;
                }
            }
            throw new Exception("message illisible");
        }
    }

    // --- Fonctions de Feron ---
    public static object Rappeler(FeronFonction f, object[] valeurs) {
        if (Volatile.Read(ref enCours) == 0) throw new InvalidOperationException("Feron ne peut pas être appelé d'un autre fil quand le programme fait autre chose");
        lock (verrou) {
            Envoyer("l3;" + Mot("appel") + "c" + f.Numero + ";l" + valeurs.Length + ";" + string.Concat(valeurs.Select(Coder)));
            for (;;) {
                var m = (List<object>)new Lecture(LireLigne()).Valeur();
                if ((string)m[0] == "rendu") return m[1];
                if ((string)m[0] == "faute") throw new FeronFaute((string)m[1], (int)(long)m[2]);
                Envoyer(Repondre(m));
            }
        }
    }
    static object Deleguer(FeronFonction f, Type voulu) {
        var appel = voulu.GetMethod("Invoke");
        var recus = appel.GetParameters().Select(p => Expression.Parameter(p.ParameterType)).ToArray();
        if (recus.Any(p => p.IsByRef)) return null;
        var valeurs = Expression.NewArrayInit(typeof(object), recus.Select(p => (Expression)Expression.Convert(p, typeof(object))));
        Expression corps = Expression.Call(Expression.Constant(f), typeof(FeronFonction).GetMethod("Appeler"), valeurs);
        if (appel.ReturnType != typeof(void)) {
            corps = Expression.Convert(Expression.Call(typeof(Hote).GetMethod("Rendu"), corps, Expression.Constant(appel.ReturnType, typeof(Type))), appel.ReturnType);
        }
        var fait = Expression.Lambda(voulu, corps, recus).Compile();
        pretees.Add(fait, f);
        return fait;
    }
    public static object Rendu(object v, Type voulu) {
        object r;
        if (Convenir(v, voulu, out r) < 0) throw new FeronRefus("type", "la fonction de Feron devait renvoyer " + Court(voulu));
        return r;
    }

    // --- Donner à .NET la valeur du type qu'il attend ---
    static bool Entier(Type t) { return t == typeof(int) || t == typeof(long) || t == typeof(short) || t == typeof(byte) || t == typeof(uint) || t == typeof(ulong) || t == typeof(ushort) || t == typeof(sbyte); }
    // Le coût départage deux méthodes du même nom ; -1 : impossible.
    static int Convenir(object v, Type t, out object r) {
        r = v;
        if (t.IsByRef) return -1;
        var nullable = Nullable.GetUnderlyingType(t);
        if (v == null) return !t.IsValueType || nullable != null ? 0 : -1;
        if (nullable != null) return Convenir(v, nullable, out r);
        if (v is long || v is ulong) {
            if (t == typeof(object)) { long n; if (v is long && (n = (long)v) >= int.MinValue && n <= int.MaxValue) r = (int)n; return 6; }
            if (Entier(t)) {
                try { r = Convert.ChangeType(v, t, Neutre); } catch (OverflowException) { return -1; }
                return t == typeof(int) ? 0 : t == typeof(long) ? 1 : 3;
            }
            if (t == typeof(double) || t == typeof(decimal) || t == typeof(float)) { r = Convert.ChangeType(v, t, Neutre); return t == typeof(double) ? 2 : 4; }
            if (t.IsEnum) { r = Enum.ToObject(t, v); return 5; }
        } else if (v is double) {
            if (t == typeof(double)) return 0;
            if (t == typeof(float)) { r = (float)(double)v; return 2; }
            if (t == typeof(decimal)) { try { r = (decimal)(double)v; return 3; } catch (OverflowException) { return -1; } }
        } else if (v is string) {
            if (t == typeof(char) && ((string)v).Length == 1) { r = ((string)v)[0]; return 1; }
            if (t.IsEnum && Enum.IsDefined(t, v)) { r = Enum.Parse(t, (string)v); return 2; }
        } else if (v is FeronFonction) {
            if (typeof(Delegate).IsAssignableFrom(t) && !t.IsAbstract) { r = Deleguer((FeronFonction)v, t); return r == null ? -1 : 1; }
        } else if (v is List<object> && !t.IsAssignableFrom(typeof(List<object>))) {
            var l = (List<object>)v;
            Type e = t.IsArray && t.GetArrayRank() == 1 ? t.GetElementType() : t.IsGenericType && t.GetGenericArguments().Length == 1 ? t.GetGenericArguments()[0] : null;
            if (e == null) return -1;
            var tableau = Array.CreateInstance(e, l.Count);
            int cout = 2;
            for (int i = 0; i < l.Count; i++) {
                object x; int c = Convenir(l[i], e, out x);
                if (c < 0) return -1;
                cout = Math.Max(cout, 2 + c);
                tableau.SetValue(x, i);
            }
            if (t.IsAssignableFrom(tableau.GetType())) { r = tableau; return cout; }
            var suite = typeof(List<>).MakeGenericType(e);
            r = t.IsAssignableFrom(suite) ? Activator.CreateInstance(suite, tableau) : null;
            return r == null ? -1 : cout + 1;
        } else if (v is Dictionary<object, object> && t.IsGenericType && t.GetGenericArguments().Length == 2) {
            var a = t.GetGenericArguments();
            var forme = typeof(Dictionary<,>).MakeGenericType(a);
            if (!t.IsAssignableFrom(forme)) return -1;
            var d = (IDictionary)Activator.CreateInstance(forme);
            foreach (var p in (Dictionary<object, object>)v) {
                object c, x;
                if (Convenir(p.Key, a[0], out c) < 0 || Convenir(p.Value, a[1], out x) < 0) return -1;
                d[c] = x;
            }
            r = d;
            return 2;
        }
        if (t == typeof(object)) return 6;
        if (!t.IsInstanceOfType(v)) return -1;
        return t == v.GetType() ? 0 : 1;
    }
    static int Preparer(ParameterInfo[] p, List<object> v, Dictionary<object, object> nommes, out object[] prets) {
        prets = null;
        bool etale = p.Length > 0 && p[p.Length - 1].IsDefined(typeof(ParamArrayAttribute), false);
        int directe = Aligner(p, v, nommes, false, out prets);
        if (directe >= 0 || !etale) return directe;
        int etalee = Aligner(p, v, nommes, true, out prets);
        return etalee < 0 ? -1 : etalee + 50;
    }
    static int Aligner(ParameterInfo[] p, List<object> v, Dictionary<object, object> nommes, bool etale, out object[] prets) {
        prets = new object[p.Length];
        int fixes = etale ? p.Length - 1 : p.Length, cout = 0, servis = 0;
        if (v.Count > fixes && !etale) return -1;
        for (int i = 0; i < fixes; i++) {
            object voulu;
            if (i < v.Count) voulu = v[i];
            else if (nommes.TryGetValue(p[i].Name, out voulu)) servis++;
            else if (p[i].IsOptional) { prets[i] = p[i].DefaultValue is DBNull ? Type.Missing : p[i].DefaultValue; cout++; continue; }
            else return -1;
            int c = Convenir(voulu, p[i].ParameterType, out prets[i]);
            if (c < 0) return -1;
            cout += c;
        }
        if (servis != nommes.Count) return -1;
        if (etale) {
            object reste;
            int c = Convenir(v.Skip(fixes).ToList(), p[fixes].ParameterType, out reste);
            if (c < 0) return -1;
            prets[fixes] = reste; cout += c;
        }
        return cout;
    }
    static T Choisir<T>(IEnumerable<T> possibles, string quoi, List<object> v, Dictionary<object, object> nommes, out object[] prets) where T : MethodBase {
        T choisi = null; prets = null; int meilleur = int.MaxValue, vus = 0;
        foreach (var m in possibles) {
            vus++;
            if (m.IsGenericMethodDefinition) continue;
            object[] essai; int c = Preparer(m.GetParameters(), v, nommes, out essai);
            if (c >= 0 && c < meilleur) { meilleur = c; choisi = m; prets = essai; }
        }
        if (choisi != null) return choisi;
        if (vus == 0) throw new FeronRefus("type", quoi + " ne s'appelle pas en C#");
        throw new FeronRefus("type", quoi + " n'accepte pas ces valeurs : " + (v.Count == 0 ? "aucune" : string.Join(", ", v.Select(x => x == null ? "null" : Court(x.GetType())))));
    }
    static object Creer(Type t, List<object> v, Dictionary<object, object> nommes) {
        // Sans précision, List contient des objets de toute sorte.
        if (t.IsGenericTypeDefinition) t = t.MakeGenericType(t.GetGenericArguments().Select(x => typeof(object)).ToArray());
        if (t.IsAbstract) throw new FeronRefus("type", "la classe " + Court(t) + " de C# ne se crée pas directement");
        if (t.IsValueType && v.Count == 0) return Activator.CreateInstance(t);
        object[] prets;
        return Choisir(t.GetConstructors(), "la classe " + Court(t), v, nommes, out prets).Invoke(prets);
    }
    static object Appeler(object f, List<object> v, Dictionary<object, object> nommes) {
        if (f is Type) return Creer((Type)f, v, nommes);
        if (f is FeronCharger) return Charger((string)v[0]);
        var d = f as Delegate;
        object[] prets;
        if (d != null) { Choisir(new[] { d.GetType().GetMethod("Invoke") }, "cette fonction", v, nommes, out prets); return d.DynamicInvoke(prets); }
        var m = f as FeronMethode;
        if (m == null) throw new FeronRefus("type", "un objet " + Genre(f) + " de C# ne s'appelle pas");
        var genre = m.Soi == null ? BindingFlags.Static : BindingFlags.Instance;
        return Choisir(Methodes(m.Classe, m.Nom, genre), m.Nom + "()", v, nommes, out prets).Invoke(m.Soi, prets);
    }
    static IEnumerable<MethodInfo> Methodes(Type t, string nom, BindingFlags genre) {
        var trouvees = t.GetMethods(Public | genre).Where(m => m.Name == nom);
        // Un tableau cache certaines méthodes derrière ses interfaces.
        return trouvees.Any() || genre == BindingFlags.Static ? trouvees : t.GetInterfaces().SelectMany(i => i.GetMethods()).Where(m => m.Name == nom);
    }

    // --- Classes ---
    static Type Trouver(string nom) {
        foreach (var a in AppDomain.CurrentDomain.GetAssemblies()) {
            Type t = a.GetType(nom, false);
            if (t != null && t.IsVisible) return t;
        }
        for (int n = 1; n <= 4; n++) {
            foreach (var a in AppDomain.CurrentDomain.GetAssemblies()) {
                Type t = a.GetType(nom + "`" + n, false);
                if (t != null && t.IsVisible) return t;
            }
        }
        // L'assemblage porte souvent le nom de son espace.
        for (var espace = nom; espace.Contains("."); ) {
            espace = espace.Substring(0, espace.LastIndexOf('.'));
            try { if (AppDomain.CurrentDomain.GetAssemblies().All(a => a.GetName().Name != espace)) { Assembly.Load(espace); return Trouver(nom); } } catch (IOException) { } catch (BadImageFormatException) { }
        }
        return null;
    }
    static object Charger(string nom) {
        var t = Trouver(nom);
        if (t != null) return t;
        int point = nom.LastIndexOf('.');
        if (point > 0 && (t = Trouver(nom.Substring(0, point))) != null) return Attribut(t, nom.Substring(point + 1));
        throw new FeronRefus("import", "C# ne connaît pas « " + nom + " » ; une bibliothèque NuGet s'installe avec « feron installer nuget:Nom »");
    }
    static object Attribut(object o, string nom) {
        if (o == (object)Langage) {
            if (nom == "charger") return new FeronCharger();
            return Trouver(nom) ?? Charger("System." + nom);
        }
        var t = o as Type;
        object soi = t == null ? o : null;
        var genre = t == null ? BindingFlags.Instance : BindingFlags.Static;
        if (t == null) t = o.GetType();
        var propriete = t.GetProperties(Public | genre).FirstOrDefault(p => p.Name == nom && p.GetIndexParameters().Length == 0);
        if (propriete != null) return propriete.GetValue(soi, null);
        var champ = t.GetField(nom, Public | genre);
        if (champ != null) return champ.GetValue(soi);
        if (Methodes(t, nom, genre).Any()) return new FeronMethode { Soi = soi, Classe = t, Nom = nom };
        if (soi == null) {
            var dedans = t.GetNestedType(nom);
            if (dedans != null) return dedans;
        }
        throw new FeronRefus("attribut", (soi == null ? "la classe " + Court(t) : "un objet " + Court(t)) + " de C# n'a pas « " + nom + " »");
    }
    static void Changer(object o, string nom, object v) {
        var t = o as Type;
        object soi = t == null ? o : null, r;
        var genre = t == null ? BindingFlags.Instance : BindingFlags.Static;
        if (t == null) t = o.GetType();
        var p = t.GetProperty(nom, Public | genre);
        var c = t.GetField(nom, Public | genre);
        var type = p != null && p.GetSetMethod() != null ? p.PropertyType : c != null && !c.IsInitOnly && !c.IsLiteral ? c.FieldType : null;
        if (type == null) throw new FeronRefus("attribut", "« " + nom + " » ne se change pas dans un objet " + Court(t) + " de C#");
        if (Convenir(v, type, out r) < 0) throw new FeronRefus("type", "« " + nom + " » attend une valeur " + Court(type));
        if (p != null) p.SetValue(soi, r, null); else c.SetValue(soi, r);
    }
    static object Generique(Type t, object rang) {
        var voulus = rang as List<object> ?? new List<object> { rang };
        var types = voulus.Select(x => x as Type ?? (x is string ? Trouver((string)x) ?? Trouver("System." + x) : null)).ToArray();
        if (types.Contains(null)) throw new FeronRefus("type", Court(t) + "[…] attend des classes de C#, comme \"String\" ou \"Int32\"");
        int n = t.GetGenericArguments().Length;
        if (n != types.Length) {
            var autre = Trouver(t.FullName.Split('`')[0] + "`" + types.Length);
            if (autre == null) throw new FeronRefus("type", Court(t) + "[…] attend " + n + " classe(s)");
            t = autre;
        }
        return t.MakeGenericType(types);
    }
    static object Indice(object o, object rang, bool ecrire, object v) {
        var suite = new List<object> { rang };
        if (rang is long && (long)rang < 0 && o is ICollection) suite[0] = (long)rang + ((ICollection)o).Count;
        object[] prets;
        if (o is Array) {
            int i = Convert.ToInt32(suite[0]);
            if (!ecrire) return ((Array)o).GetValue(i);
            object r;
            if (Convenir(v, o.GetType().GetElementType(), out r) < 0) throw new FeronRefus("type", "ce tableau n'accepte pas cette valeur");
            ((Array)o).SetValue(r, i);
            return null;
        }
        if (ecrire) suite.Add(v);
        var indices = o.GetType().GetProperties(Public | BindingFlags.Instance).Where(p => p.GetIndexParameters().Length == 1);
        var acces = indices.Select(p => ecrire ? p.GetSetMethod() : p.GetGetMethod()).Where(m => m != null);
        return Choisir(acces, "l'indice d'un objet " + Genre(o), suite, new Dictionary<object, object>(), out prets).Invoke(o, prets);
    }
    static int Comparer(object a, object b) {
        object r;
        if (Convenir(b, a.GetType(), out r) >= 0 && a is IComparable) return ((IComparable)a).CompareTo(r);
        if (Convenir(a, b.GetType(), out r) >= 0 && b is IComparable) return -((IComparable)b).CompareTo(r);
        throw new FeronRefus("type", "un objet " + Genre(a) + " de C# ne se compare pas à un objet " + Genre(b));
    }
    static bool Egaux(object a, object b) {
        if (a == null || b == null) return a == b;
        object r;
        return a.Equals(b) || (Convenir(b, a.GetType(), out r) >= 0 && a.Equals(r)) || (Convenir(a, b.GetType(), out r) >= 0 && b.Equals(r));
    }
    static readonly Dictionary<string, string> Operateurs = new Dictionary<string, string> { { "+", "op_Addition" }, { "-", "op_Subtraction" }, { "*", "op_Multiply" }, { "/", "op_Division" }, { "%", "op_Modulus" } };
    static object Calculer(string op, object a, object b) {
        string nom; object[] prets;
        if (Operateurs.TryGetValue(op, out nom)) {
            foreach (var porteur in new[] { a, b }) {
                if (porteur == null) continue;
                var m = porteur.GetType().GetMethods(BindingFlags.Public | BindingFlags.Static).Where(x => x.Name == nom).ToArray();
                if (m.Length > 0) return Choisir(m, "« " + op + " »", new List<object> { a, b }, new Dictionary<object, object>(), out prets).Invoke(null, prets);
            }
        }
        throw new FeronRefus("type", "« " + op + " » ne s'emploie pas avec un objet de C#");
    }
    static string Ecrire(object o) {
        if (o == (object)Langage) return "<C#>";
        if (o is Type) return "<classe " + Court((Type)o) + " de C#>";
        if (o is FeronMethode) return "<fonction " + ((FeronMethode)o).Nom + " de C#>";
        if (o is Exception) return Court(o.GetType()) + " : " + ((Exception)o).Message;
        var ecrit = Convert.ToString(o, Neutre);
        return ecrit == o.GetType().ToString() ? "<" + Genre(o) + " de C#>" : ecrit;
    }
    static object Attendre(object o) {
        var tache = o as Task;
        if (tache == null) throw new FeronRefus("type", "un objet " + Genre(o) + " de C# ne s'attend pas");
        tache.GetAwaiter().GetResult();
        for (var t = o.GetType(); t != null; t = t.BaseType) {
            if (t.IsGenericType && t.GetGenericTypeDefinition() == typeof(Task<>)) {
                return t.GetGenericArguments()[0].Name == "VoidTaskResult" ? null : t.GetProperty("Result").GetValue(o, null);
            }
        }
        return null;
    }

    // --- Demandes ---
    static object Traiter(string quoi, List<object> v) {
        var aucun = new Dictionary<object, object>();
        switch (quoi) {
            case "bonjour": return Environment.Version.ToString();
            case "charger": return Charger((string)v[0]);
            case "depuis": return (string)v[0] == "" ? Attribut(Langage, (string)v[1]) : Charger(v[0] + "." + v[1]);
            case "attribut": return Attribut(v[0], (string)v[1]);
            case "changer": Changer(v[0], (string)v[1], v[2]); return null;
            case "retirer": throw new FeronRefus("attribut", "un attribut de C# ne se retire pas");
            case "appeler": return Appeler(v[0], (List<object>)v[1], (Dictionary<object, object>)v[2]);
            case "methode": return Appeler(Attribut(v[0], (string)v[1]), (List<object>)v[2], (Dictionary<object, object>)v[3]);
            case "element": return v[0] is Type ? Generique((Type)v[0], v[1]) : Indice(v[0], v[1], false, null);
            case "changer_element": return Indice(v[0], v[1], true, v[2]);
            case "retirer_element": {
                var nom = v[0] is IDictionary || v[1] is string ? "Remove" : "RemoveAt";
                Appeler(new FeronMethode { Soi = v[0], Classe = v[0].GetType(), Nom = nom }, new List<object> { v[1] }, aucun);
                return null;
            }
            case "calculer": return Calculer((string)v[0], v[1], v[2]);
            case "comparer":
                switch ((string)v[0]) {
                    case "==": return Egaux(v[1], v[2]);
                    case "!=": return !Egaux(v[1], v[2]);
                    case "<": return Comparer(v[1], v[2]) < 0;
                    case "<=": return Comparer(v[1], v[2]) <= 0;
                    case ">": return Comparer(v[1], v[2]) > 0;
                    case ">=": return Comparer(v[1], v[2]) >= 0;
                }
                return ((IEnumerable)(v[2] is IDictionary ? ((IDictionary)v[2]).Keys : v[2])).Cast<object>().Any(x => Egaux(x, v[1]));
            case "vrai": return !(v[0] is ICollection) || ((ICollection)v[0]).Count > 0;
            case "texte": return Ecrire(v[0]);
            case "longueur": {
                if (v[0] is ICollection) return ((ICollection)v[0]).Count;
                foreach (var nom in new[] { "Count", "Length" }) {
                    var p = v[0].GetType().GetProperty(nom, typeof(int));
                    if (p != null) return p.GetValue(v[0], null);
                }
                throw new FeronRefus("type", "un objet " + Genre(v[0]) + " de C# n'a pas de longueur");
            }
            case "paires": {
                var d = v[0] as IDictionary;
                if (d == null) throw new FeronRefus("type", "un objet " + Genre(v[0]) + " de C# n'est pas un dictionnaire");
                return d;
            }
            case "est_un": return v[1] is Type && (((Type)v[1]).IsInstanceOfType(v[0]) || (v[0] != null && v[0].GetType().IsGenericType && v[0].GetType().GetGenericTypeDefinition() == (Type)v[1]));
            case "iterer": {
                var suite = v[0] is IDictionary ? ((IDictionary)v[0]).Keys : v[0] as IEnumerable;
                if (suite != null) return new FeronLecteur { Suite = suite.GetEnumerator() };
                if (v[0] is IEnumerator) return new FeronLecteur { Suite = (IEnumerator)v[0] };
                throw new FeronRefus("type", "un objet " + Genre(v[0]) + " de C# ne se parcourt pas");
            }
            case "suivant": return ((FeronLecteur)v[0]).Suite;
            case "attendre": return Attendre(v[0]);
            case "fermer": if (v[0] is IDisposable) ((IDisposable)v[0]).Dispose(); return null;
        }
        throw new Exception("demande inconnue : " + quoi);
    }
    static string Repondre(List<object> m) {
        Interlocked.Increment(ref enCours);
        try {
            var quoi = (string)m[0];
            foreach (var n in (List<object>)m[1]) Rendre((long)n);
            var r = Traiter(quoi, m.GetRange(2, m.Count - 2));
            var tete = "l2;" + Mot("rendu");
            if (quoi == "suivant") { var s = (IEnumerator)r; return tete + (s.MoveNext() ? "l1;" + Coder(s.Current) : "l0;"); }
            if (quoi == "paires") {
                var d = (IDictionary)r; var ecrit = new StringBuilder(tete + "m" + d.Count + ";");
                foreach (var c in d.Keys) ecrit.Append(Coder(c)).Append(Coder(d[c]));
                return ecrit.ToString();
            }
            return tete + Coder(r);
        } catch (Exception e) { return Faute(e); } finally { Interlocked.Decrement(ref enCours); }
    }
    static string Faute(Exception e) {
        for (var x = e; x != null; x = x.InnerException) {
            if (x is FeronFaute) return "l5;" + Mot("faute") + Mot("Feron") + Mot(x.Message) + "i" + ((FeronFaute)x).Numero + ";n";
        }
        while ((e is TargetInvocationException || e is AggregateException) && e.InnerException != null) e = e.InnerException;
        var refus = e as FeronRefus;
        if (refus != null) return "l5;" + Mot("faute") + Mot(refus.Quoi) + Mot(e.Message) + "nn";
        return "l5;" + Mot("faute") + Mot(Court(e.GetType())) + Mot(e.Message) + "n" + Garder(e);
    }

    static IEnumerable<string> Bibliotheques(string racine) {
        for (var d = new DirectoryInfo(racine); d != null; d = d.Parent) {
            var dossier = Path.Combine(d.FullName, "bibliotheques", "csharp");
            if (Directory.Exists(dossier)) return Directory.GetFiles(dossier, "*.dll");
        }
        return new string[0];
    }
    public static void Lancer(string racine) {
        entree = Console.OpenStandardInput();
        sortie = Console.OpenStandardOutput();
        Console.SetOut(new FeronSortie());
        var fichiers = Bibliotheques(racine).ToArray();
        AppDomain.CurrentDomain.AssemblyResolve += (_, demande) => {
            var voulu = new AssemblyName(demande.Name).Name;
            var fichier = fichiers.FirstOrDefault(f => Path.GetFileNameWithoutExtension(f) == voulu);
            return fichier == null ? null : Assembly.LoadFrom(fichier);
        };
        foreach (var f in fichiers) { try { Assembly.LoadFrom(f); } catch (BadImageFormatException) { } catch (FileLoadException) { } }
        for (;;) Envoyer(Repondre((List<object>)new Lecture(LireLigne()).Valeur()));
    }
}
