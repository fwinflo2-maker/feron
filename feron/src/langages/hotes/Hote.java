// Hôte Java de Feron : charge des classes et répond aux demandes, une par
// ligne. Voir protocole.rs. Se lance sans compilation, avec Java 11 ou plus.
import java.io.*;
import java.lang.invoke.*;
import java.lang.reflect.*;
import java.math.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.stream.BaseStream;

public class Hote {
    static class Refus extends RuntimeException {
        final String quoi;
        Refus(String quoi, String message) { super(message); this.quoi = quoi; }
    }
    static class FauteFeron extends RuntimeException {
        final long numero;
        FauteFeron(String message, long numero) { super(message); this.numero = numero; }
    }
    static class Fonction { final int numero; Fonction(int n) { numero = n; } }
    // Méthodes du même nom, liées à un objet ou à leur classe.
    static class Liee { final Object soi; final Class<?> classe; final String nom; Liee(Object s, Class<?> c, String n) { soi = s; classe = c; nom = n; } }
    static class Lecteur { final Iterator<?> suite; Lecteur(Iterator<?> s) { suite = s; } }
    static final Object LANGAGE = new Object(), CHARGER = new Object(), IMPOSSIBLE = new Object();

    // --- Messages ---
    static final InputStream entree = new BufferedInputStream(System.in, 65536);
    static final OutputStream sortie = new FileOutputStream(FileDescriptor.out);
    static final AtomicInteger enCours = new AtomicInteger();
    static String lireLigne() throws IOException {
        StringBuilder ligne = new StringBuilder();
        for (int o; (o = entree.read()) != '\n'; ligne.append((char) o)) if (o < 0) System.exit(0);
        return ligne.toString();
    }
    static void envoyer(String texte) {
        try {
            synchronized (sortie) { sortie.write(("\u0001F" + texte + "\n").getBytes(StandardCharsets.ISO_8859_1)); sortie.flush(); }
        } catch (IOException e) { System.exit(0); }
    }
    static String mot(String t) { return "s" + Base64.getEncoder().encodeToString(String.valueOf(t).getBytes(StandardCharsets.UTF_8)) + ";"; }

    // --- Objets gardés pour Feron ---
    static class Place { final Object objet; int combien; Place(Object o) { objet = o; } }
    static final Map<Long, Place> objets = new HashMap<>();
    static final Map<Object, Long> numeros = new IdentityHashMap<>();
    static final Map<Integer, Fonction> fonctions = new HashMap<>();
    static long suivant = 1;
    static String garder(Object o) {
        Long n = numeros.get(o);
        if (n == null) { n = suivant++; numeros.put(o, n); objets.put(n, new Place(o)); }
        objets.get(n).combien++;
        return "o" + n + ";" + mot(genre(o)).substring(1);
    }
    static void rendre(long n) {
        Place p = objets.get(n);
        if (p != null && --p.combien <= 0) { objets.remove(n); numeros.remove(p.objet); }
    }
    static String genre(Object o) {
        if (o instanceof Class) return "classe";
        if (o instanceof Liee || o == CHARGER) return "fonction";
        String nom = o.getClass().getSimpleName();
        return nom.isEmpty() ? o.getClass().getName() : nom;
    }
    static Fonction pretee(Object v) {
        if (v == null || !Proxy.isProxyClass(v.getClass())) return null;
        InvocationHandler h = Proxy.getInvocationHandler(v);
        return h instanceof Rappel ? ((Rappel) h).fonction : null;
    }
    static boolean simple(Object v) {
        if (v == null || v instanceof String || v instanceof Boolean || v instanceof Character || v instanceof Byte || v instanceof Short || v instanceof Integer
            || v instanceof Long || v instanceof Float || v instanceof Double || v instanceof BigInteger || v instanceof BigDecimal) return true;
        if (!v.getClass().isArray()) return false;
        for (int i = 0; i < Array.getLength(v); i++) if (!simple(Array.get(v, i))) return false;
        return true;
    }
    static String coder(Object v) {
        if (v == null) return "n";
        if (v instanceof Boolean) return (Boolean) v ? "t" : "f";
        if (v instanceof String || v instanceof Character) return mot(v.toString());
        if (v instanceof BigDecimal) return "e" + ((BigDecimal) v).toPlainString() + ";";
        if (v instanceof Float || v instanceof Double) return "d" + v + ";";
        if (v instanceof BigInteger || v instanceof Byte || v instanceof Short || v instanceof Integer || v instanceof Long) return "i" + v + ";";
        Fonction f = v instanceof Fonction ? (Fonction) v : pretee(v);
        if (f != null) return "c" + f.numero + ";";
        // Un tableau de données se copie ; une collection reste ici.
        if (simple(v)) {
            int n = Array.getLength(v);
            StringBuilder ecrit = new StringBuilder("l" + n + ";");
            for (int i = 0; i < n; i++) ecrit.append(coder(Array.get(v, i)));
            return ecrit.toString();
        }
        return garder(v);
    }
    static class Lecture {
        final String ligne; int i;
        Lecture(String l) { ligne = l; }
        String champ() { int f = ligne.indexOf(';', i); String c = ligne.substring(i, f); i = f + 1; return c; }
        Object valeur() {
            switch (ligne.charAt(i++)) {
                case 'n': return null;
                case 't': return true;
                case 'f': return false;
                case 'i': { BigInteger n = new BigInteger(champ()); return n.bitLength() < 64 ? (Object) n.longValue() : n; }
                case 'd': return Double.valueOf(champ());
                case 'e': return new BigDecimal(champ());
                case 's': return new String(Base64.getDecoder().decode(champ()), StandardCharsets.UTF_8);
                case 'l': { int n = Integer.parseInt(champ()); List<Object> l = new ArrayList<>(n); while (n-- > 0) l.add(valeur()); return l; }
                case 'm': { int n = Integer.parseInt(champ()); Map<Object, Object> m = new LinkedHashMap<>(); while (n-- > 0) { Object c = valeur(); m.put(c, valeur()); } return m; }
                case 'r': { long n = Long.parseLong(champ()); return n == 0 ? LANGAGE : objets.get(n).objet; }
                case 'c': return fonctions.computeIfAbsent(Integer.valueOf(champ()), Fonction::new);
            }
            throw new IllegalStateException("message illisible");
        }
    }

    // --- Fonctions de Feron ---
    @SuppressWarnings("unchecked")
    static Object rappeler(Fonction f, Object[] valeurs) throws IOException {
        if (enCours.get() == 0) throw new IllegalStateException("Feron ne peut pas être appelé d'un autre fil quand le programme fait autre chose");
        synchronized (entree) {
            StringBuilder m = new StringBuilder("l3;" + mot("appel") + "c" + f.numero + ";l" + valeurs.length + ";");
            for (Object v : valeurs) m.append(coder(v));
            envoyer(m.toString());
            for (;;) {
                List<Object> r = (List<Object>) new Lecture(lireLigne()).valeur();
                if ("rendu".equals(r.get(0))) return r.get(1);
                if ("faute".equals(r.get(0))) throw new FauteFeron((String) r.get(1), (Long) r.get(2));
                envoyer(repondre(r));
            }
        }
    }
    static class Rappel implements InvocationHandler {
        final Fonction fonction;
        Rappel(Fonction f) { fonction = f; }
        public Object invoke(Object soi, Method m, Object[] recus) throws Throwable {
            if (m.getDeclaringClass() == Object.class) {
                switch (m.getName()) {
                    case "equals": return soi == recus[0];
                    case "hashCode": return System.identityHashCode(soi);
                    default: return "<fonction de Feron>";
                }
            }
            if (m.isDefault()) {
                Class<?> c = m.getDeclaringClass();
                MethodType type = MethodType.methodType(m.getReturnType(), m.getParameterTypes());
                return MethodHandles.lookup().findSpecial(c, m.getName(), type, c).bindTo(soi).invokeWithArguments(recus == null ? new Object[0] : recus);
            }
            Object r = rappeler(fonction, recus == null ? new Object[0] : recus);
            if (m.getReturnType() == void.class) return null;
            int[] cout = {0};
            Object rendu = convenir(r, m.getReturnType(), cout);
            if (rendu == IMPOSSIBLE) throw new Refus("type", "la fonction de Feron devait renvoyer " + m.getReturnType().getSimpleName());
            return rendu;
        }
    }
    static Method seule(Class<?> t) {
        Method trouvee = null;
        for (Method m : t.getMethods()) {
            if (!Modifier.isAbstract(m.getModifiers())) continue;
            // Comparator déclare aussi equals, que tout objet a déjà.
            try { Object.class.getMethod(m.getName(), m.getParameterTypes()); continue; } catch (NoSuchMethodException e) { }
            if (trouvee != null && !trouvee.getName().equals(m.getName())) return null;
            trouvee = m;
        }
        return trouvee;
    }

    // --- Donner à Java la valeur du type qu'il attend ---
    static final Map<Class<?>, Class<?>> BOITES = Map.of(int.class, Integer.class, long.class, Long.class, double.class, Double.class, float.class, Float.class,
        short.class, Short.class, byte.class, Byte.class, char.class, Character.class, boolean.class, Boolean.class);
    // Ajoute à `cout` ce qui départage deux méthodes du même nom.
    @SuppressWarnings({"unchecked", "rawtypes"})
    static Object convenir(Object v, Class<?> t, int[] cout) {
        if (v == null) return t.isPrimitive() ? IMPOSSIBLE : null;
        boolean nu = t.isPrimitive();
        if (nu) t = BOITES.get(t); else if (BOITES.containsValue(t)) cout[0]++;
        if (v instanceof Long) {
            long n = (Long) v;
            if (t == Integer.class || t == Object.class || t == Number.class || t == Comparable.class || t == Serializable.class) {
                cout[0] += t == Integer.class ? 0 : 6;
                if (n == (int) n) return (int) n;
                return t == Integer.class ? IMPOSSIBLE : v;
            }
            if (t == Long.class) { cout[0] += 1; return v; }
            if (t == Double.class) { cout[0] += 2; return (double) n; }
            if (t == Float.class) { cout[0] += 4; return (float) n; }
            if (t == Short.class) { cout[0] += 3; return n == (short) n ? (Object) (short) n : IMPOSSIBLE; }
            if (t == Byte.class) { cout[0] += 3; return n == (byte) n ? (Object) (byte) n : IMPOSSIBLE; }
            if (t == BigInteger.class) { cout[0] += 4; return BigInteger.valueOf(n); }
            if (t == BigDecimal.class) { cout[0] += 5; return BigDecimal.valueOf(n); }
            return IMPOSSIBLE;
        }
        if (v instanceof Double) {
            if (t == Float.class) { cout[0] += 2; return ((Double) v).floatValue(); }
            if (t == BigDecimal.class) { cout[0] += 4; return BigDecimal.valueOf((Double) v); }
        }
        if (v instanceof String) {
            if (t == Character.class) { cout[0] += 2; return ((String) v).length() == 1 ? (Object) ((String) v).charAt(0) : IMPOSSIBLE; }
            if (t.isEnum()) {
                cout[0] += 3;
                try { return Enum.valueOf((Class) t, (String) v); } catch (IllegalArgumentException e) { return IMPOSSIBLE; }
            }
        }
        if (v instanceof Fonction && t != Object.class) {
            if (!t.isInterface() || seule(t) == null) return IMPOSSIBLE;
            cout[0] += 1;
            ClassLoader chargeur = t.getClassLoader() == null ? Hote.class.getClassLoader() : t.getClassLoader();
            return Proxy.newProxyInstance(chargeur, new Class<?>[] {t}, new Rappel((Fonction) v));
        }
        if (v instanceof ArrayList && !t.isInstance(v)) {
            List<Object> l = (List<Object>) v;
            cout[0] += 3;
            if (t.isArray()) {
                Object tableau = Array.newInstance(t.getComponentType(), l.size());
                int[] plus = {0};
                for (int i = 0; i < l.size(); i++) {
                    int[] un = {0};
                    Object x = convenir(l.get(i), t.getComponentType(), un);
                    if (x == IMPOSSIBLE) return IMPOSSIBLE;
                    plus[0] = Math.max(plus[0], un[0]);
                    Array.set(tableau, i, x);
                }
                cout[0] += plus[0];
                return tableau;
            }
            if (t.isAssignableFrom(LinkedHashSet.class)) return new LinkedHashSet<>((List<Object>) dedans(l));
            return IMPOSSIBLE;
        }
        if (!t.isInstance(v)) return IMPOSSIBLE;
        cout[0] += t == Object.class ? 6 : t == v.getClass() ? 0 : 1;
        return objets.isEmpty() || !numeros.containsKey(v) ? dedans(v) : v;
    }
    // Les entiers d'une liste de Feron deviennent des Integer, comme en Java.
    @SuppressWarnings("unchecked")
    static Object dedans(Object v) {
        if (v instanceof Long && (Long) v == ((Long) v).intValue()) return ((Long) v).intValue();
        if (v != null && v.getClass() == ArrayList.class) ((List<Object>) v).replaceAll(Hote::dedans);
        if (v != null && v.getClass() == LinkedHashMap.class) {
            Map<Object, Object> m = new LinkedHashMap<>();
            ((Map<Object, Object>) v).forEach((c, x) -> m.put(dedans(c), dedans(x)));
            return m;
        }
        return v;
    }
    static Object[] aligner(Class<?>[] p, List<Object> v, boolean etale, int[] cout) {
        int fixes = etale ? p.length - 1 : p.length;
        if (etale ? v.size() < fixes : v.size() != fixes) return null;
        Object[] prets = new Object[p.length];
        for (int i = 0; i < fixes; i++) if ((prets[i] = convenir(v.get(i), p[i], cout)) == IMPOSSIBLE) return null;
        if (etale) {
            cout[0] += 50;
            if ((prets[fixes] = convenir(new ArrayList<>(v.subList(fixes, v.size())), p[fixes], cout)) == IMPOSSIBLE) return null;
        }
        return prets;
    }
    static Object choisir(List<? extends Executable> possibles, Object soi, String quoi, List<Object> v) throws Throwable {
        Executable choisie = null; Object[] prets = null; int meilleur = Integer.MAX_VALUE;
        for (Executable m : possibles) for (int e = 0; e <= (m.isVarArgs() ? 1 : 0); e++) {
            int[] cout = {0};
            Object[] essai = aligner(m.getParameterTypes(), v, e == 1, cout);
            if (essai != null && cout[0] < meilleur) { meilleur = cout[0]; choisie = m; prets = essai; }
        }
        if (choisie == null) {
            StringJoiner recus = new StringJoiner(", ");
            for (Object x : v) recus.add(x == null ? "null" : x instanceof Fonction ? "fonction" : x.getClass().getSimpleName());
            throw new Refus("type", quoi + " n'accepte pas ces valeurs : " + (v.isEmpty() ? "aucune" : recus));
        }
        try {
            return choisie instanceof Method ? ((Method) choisie).invoke(soi, prets) : ((Constructor<?>) choisie).newInstance(prets);
        } catch (InvocationTargetException e) { throw e.getCause(); }
    }

    // --- Classes ---
    static Class<?> trouver(String nom) {
        for (String essai = nom; ; ) {
            try { return Class.forName(essai, true, ClassLoader.getSystemClassLoader()); } catch (ClassNotFoundException | NoClassDefFoundError e) { }
            // Une classe dans une autre s'écrit avec $.
            int point = essai.lastIndexOf('.');
            if (point < 0) return null;
            essai = essai.substring(0, point) + "$" + essai.substring(point + 1);
        }
    }
    static Object charger(String nom) throws Throwable {
        // « java.util » arrive ici sans « java. ».
        for (String essai : new String[] {nom, "java." + nom, "java.lang." + nom}) {
            Class<?> c = trouver(essai);
            if (c != null) return c;
            int point = essai.lastIndexOf('.');
            if (point > 0 && (c = trouver(essai.substring(0, point))) != null) return attribut(c, essai.substring(point + 1));
        }
        throw new Refus("import", "Java ne connaît pas « " + nom + " » ; une bibliothèque de Maven s'installe avec « feron installer maven:groupe:nom:version »");
    }
    static boolean ouverte(Class<?> c) {
        for (Class<?> x = c; x != null; x = x.getEnclosingClass()) if (!Modifier.isPublic(x.getModifiers())) return false;
        return c.getModule().isExported(c.getPackageName(), Hote.class.getModule());
    }
    // Une classe cachée s'emploie à travers ses parents publics.
    static void lignee(Class<?> c, Set<Class<?>> vues) {
        if (c == null || !vues.add(c)) return;
        lignee(c.getSuperclass(), vues);
        for (Class<?> i : c.getInterfaces()) lignee(i, vues);
    }
    static List<Method> methodes(Class<?> classe, String nom, boolean statique) {
        Set<Class<?>> vues = new LinkedHashSet<>();
        lignee(classe, vues);
        if (!statique) vues.add(Object.class);
        List<Method> trouvees = new ArrayList<>();
        Set<String> signatures = new HashSet<>();
        for (Class<?> c : vues) if (ouverte(c)) for (Method m : c.getMethods()) {
            if (!m.getName().equals(nom) || Modifier.isStatic(m.getModifiers()) != statique || m.isBridge() || !ouverte(m.getDeclaringClass())) continue;
            if (signatures.add(Arrays.toString(m.getParameterTypes()))) trouvees.add(m);
        }
        return trouvees;
    }
    static Field champ(Class<?> c, String nom, boolean statique) {
        try { Field f = c.getField(nom); return Modifier.isStatic(f.getModifiers()) == statique && ouverte(f.getDeclaringClass()) ? f : null; } catch (NoSuchFieldException e) { return null; }
    }
    static Object attribut(Object o, String nom) throws Throwable {
        if (o == LANGAGE) return nom.equals("charger") ? CHARGER : charger(nom);
        boolean statique = o instanceof Class;
        Class<?> c = statique ? (Class<?>) o : o.getClass();
        if (o.getClass().isArray() && nom.equals("length")) return Array.getLength(o);
        Field f = champ(c, nom, statique);
        if (f != null) return f.get(statique ? null : o);
        if (!methodes(c, nom, statique).isEmpty()) return new Liee(statique ? null : o, c, nom);
        if (statique) {
            for (Class<?> d : c.getClasses()) if (d.getSimpleName().equals(nom)) return d;
            // Ce que toute classe sait dire d'elle-même : getName, isInterface…
            if (!methodes(Class.class, nom, false).isEmpty()) return new Liee(o, Class.class, nom);
        }
        throw new Refus("attribut", (statique ? "la classe " + c.getSimpleName() : "un objet " + genre(o)) + " de Java n'a pas « " + nom + " »");
    }
    static Object appeler(Object f, List<Object> v, Map<?, ?> nommes) throws Throwable {
        if (!nommes.isEmpty()) throw new Refus("type", "Java ne connaît pas les valeurs nommées : donnez-les dans l'ordre");
        if (f == CHARGER) return charger((String) v.get(0));
        if (f instanceof Class) {
            Class<?> c = (Class<?>) f;
            if (c.isInterface() || Modifier.isAbstract(c.getModifiers())) throw new Refus("type", "la classe " + c.getSimpleName() + " de Java ne se crée pas directement");
            return choisir(Arrays.asList(c.getConstructors()), null, "la classe " + c.getSimpleName(), v);
        }
        if (f instanceof Liee) { Liee l = (Liee) f; return choisir(methodes(l.classe, l.nom, l.soi == null), l.soi, l.nom + "()", v); }
        Set<Class<?>> vues = new LinkedHashSet<>();
        lignee(f.getClass(), vues);
        for (Class<?> c : vues) if (c.isInterface() && ouverte(c) && seule(c) != null) return choisir(List.of(seule(c)), f, "cette fonction", v);
        throw new Refus("type", "un objet " + genre(f) + " de Java ne s'appelle pas");
    }
    static void changer(Object o, String nom, Object v) throws Throwable {
        boolean statique = o instanceof Class;
        Field f = champ(statique ? (Class<?>) o : o.getClass(), nom, statique);
        if (f == null || Modifier.isFinal(f.getModifiers())) throw new Refus("attribut", "« " + nom + " » ne se change pas dans un objet " + genre(o) + " de Java");
        Object x = convenir(v, f.getType(), new int[1]);
        if (x == IMPOSSIBLE) throw new Refus("type", "« " + nom + " » attend une valeur " + f.getType().getSimpleName());
        f.set(statique ? null : o, x);
    }
    static int rang(Object o, Object i) {
        if (!(i instanceof Long)) throw new Refus("type", "l'indice d'un objet " + genre(o) + " est un entier");
        int n = Math.toIntExact((Long) i);
        return n < 0 ? n + longueur(o) : n;
    }
    static int longueur(Object o) {
        if (o instanceof Collection) return ((Collection<?>) o).size();
        if (o instanceof Map) return ((Map<?, ?>) o).size();
        if (o instanceof CharSequence) return ((CharSequence) o).length();
        if (o.getClass().isArray()) return Array.getLength(o);
        throw new Refus("type", "un objet " + genre(o) + " de Java n'a pas de longueur");
    }
    @SuppressWarnings("unchecked")
    static Object ranger(Object o, Object c, Object v) {
        if (o instanceof Map) ((Map<Object, Object>) o).put(dedans(c), dedans(v));
        else if (o instanceof List) ((List<Object>) o).set(rang(o, c), dedans(v));
        else if (o.getClass().isArray()) {
            Object x = convenir(v, o.getClass().getComponentType(), new int[1]);
            if (x == IMPOSSIBLE) throw new Refus("type", "ce tableau n'accepte pas cette valeur");
            Array.set(o, rang(o, c), x);
        } else throw new Refus("type", "un objet " + genre(o) + " de Java n'a pas d'indices");
        return null;
    }
    static boolean egaux(Object a, Object b) {
        if (a == null || b == null) return a == b;
        if (a.equals(b)) return true;
        Object x = convenir(b, a.getClass(), new int[1]), y = convenir(a, b.getClass(), new int[1]);
        return x != IMPOSSIBLE && a.equals(x) || y != IMPOSSIBLE && b.equals(y);
    }
    @SuppressWarnings("unchecked")
    static int comparer(Object a, Object b) {
        Object x = b == null ? IMPOSSIBLE : convenir(b, a.getClass(), new int[1]);
        if (a instanceof Comparable && x != IMPOSSIBLE) return ((Comparable<Object>) a).compareTo(x);
        throw new Refus("type", "un objet " + genre(a) + " de Java ne se compare pas à cette valeur");
    }
    static Iterator<?> suite(Object o) {
        if (o instanceof Iterable) return ((Iterable<?>) o).iterator();
        if (o instanceof Map) return ((Map<?, ?>) o).keySet().iterator();
        if (o instanceof Iterator) return (Iterator<?>) o;
        if (o instanceof BaseStream) return ((BaseStream<?, ?>) o).iterator();
        if (o.getClass().isArray()) { List<Object> l = new ArrayList<>(); for (int i = 0; i < Array.getLength(o); i++) l.add(Array.get(o, i)); return l.iterator(); }
        throw new Refus("type", "un objet " + genre(o) + " de Java ne se parcourt pas");
    }
    static String ecrire(Object o) {
        if (o == LANGAGE) return "<Java>";
        if (o instanceof Class) return "<classe " + ((Class<?>) o).getSimpleName() + " de Java>";
        if (o instanceof Liee) return "<fonction " + ((Liee) o).nom + " de Java>";
        if (o instanceof Throwable) return o.getClass().getSimpleName() + " : " + ((Throwable) o).getMessage();
        return o.toString();
    }

    // --- Demandes ---
    @SuppressWarnings("unchecked")
    static Object traiter(String quoi, List<Object> v) throws Throwable {
        Object o = v.isEmpty() ? null : v.get(0);
        switch (quoi) {
            case "bonjour": return System.getProperty("java.version");
            case "charger": return charger((String) o);
            case "depuis": return charger(o.equals("") ? (String) v.get(1) : o + "." + v.get(1));
            case "attribut": return attribut(o, (String) v.get(1));
            case "changer": changer(o, (String) v.get(1), v.get(2)); return null;
            case "retirer": throw new Refus("attribut", "un attribut de Java ne se retire pas");
            case "appeler": return appeler(o, (List<Object>) v.get(1), (Map<?, ?>) v.get(2));
            case "methode": return appeler(attribut(o, (String) v.get(1)), (List<Object>) v.get(2), (Map<?, ?>) v.get(3));
            case "element": {
                Object c = v.get(1);
                if (o instanceof Map) {
                    Object cle = dedans(c);
                    if (!((Map<?, ?>) o).containsKey(cle)) throw new Refus("acces", "la clé " + cle + " est absente");
                    return ((Map<?, ?>) o).get(cle);
                }
                if (o instanceof List) return ((List<?>) o).get(rang(o, c));
                if (o.getClass().isArray()) return Array.get(o, rang(o, c));
                throw new Refus("type", "un objet " + genre(o) + " de Java n'a pas d'indices");
            }
            case "changer_element": return ranger(o, v.get(1), v.get(2));
            case "retirer_element":
                if (o instanceof Map) ((Map<?, ?>) o).remove(dedans(v.get(1)));
                else ((List<?>) o).remove(rang(o, v.get(1)));
                return null;
            case "calculer": throw new Refus("type", "« " + o + " » ne s'emploie pas avec un objet de Java");
            case "comparer": {
                Object a = v.get(1), b = v.get(2);
                switch ((String) o) {
                    case "==": return egaux(a, b);
                    case "!=": return !egaux(a, b);
                    case "<": return comparer(a, b) < 0;
                    case "<=": return comparer(a, b) <= 0;
                    case ">": return comparer(a, b) > 0;
                    case ">=": return comparer(a, b) >= 0;
                }
                if (b instanceof Collection) return ((Collection<?>) b).contains(dedans(a));
                if (b instanceof Map) return ((Map<?, ?>) b).containsKey(dedans(a));
                for (Iterator<?> s = suite(b); s.hasNext();) if (egaux(s.next(), a)) return true;
                return false;
            }
            case "vrai": return o instanceof Collection ? !((Collection<?>) o).isEmpty() : !(o instanceof Map) || !((Map<?, ?>) o).isEmpty();
            case "texte": return ecrire(o);
            case "longueur": return longueur(o);
            case "paires":
                if (o instanceof Map) return o;
                throw new Refus("type", "un objet " + genre(o) + " de Java n'est pas un dictionnaire");
            case "est_un": return v.get(1) instanceof Class && ((Class<?>) v.get(1)).isInstance(o);
            case "iterer": return new Lecteur(suite(o));
            case "suivant": return ((Lecteur) o).suite;
            case "attendre":
                if (o instanceof Future) try { return ((Future<?>) o).get(); } catch (ExecutionException e) { throw e.getCause(); }
                throw new Refus("type", "un objet " + genre(o) + " de Java ne s'attend pas");
            case "fermer": if (o instanceof AutoCloseable) ((AutoCloseable) o).close(); return null;
        }
        throw new IllegalStateException("demande inconnue : " + quoi);
    }
    static String repondre(List<Object> m) {
        enCours.incrementAndGet();
        try {
            String quoi = (String) m.get(0), tete = "l2;" + mot("rendu");
            for (Object n : (List<?>) m.get(1)) rendre((Long) n);
            Object r = traiter(quoi, m.subList(2, m.size()));
            if (quoi.equals("suivant")) { Iterator<?> s = (Iterator<?>) r; return tete + (s.hasNext() ? "l1;" + coder(s.next()) : "l0;"); }
            if (quoi.equals("paires")) {
                StringBuilder ecrit = new StringBuilder(tete + "m" + ((Map<?, ?>) r).size() + ";");
                ((Map<?, ?>) r).forEach((c, x) -> ecrit.append(coder(c)).append(coder(x)));
                return ecrit.toString();
            }
            return tete + coder(r);
        } catch (Throwable e) { return faute(e); } finally { enCours.decrementAndGet(); }
    }
    static String faute(Throwable e) {
        int pas = 0;
        for (Throwable x = e; x != null && pas++ < 50; x = x.getCause())
            if (x instanceof FauteFeron) return "l5;" + mot("faute") + mot("Feron") + mot(x.getMessage()) + "i" + ((FauteFeron) x).numero + ";n";
        if (e instanceof UndeclaredThrowableException && e.getCause() != null) e = e.getCause();
        String message = e.getMessage() == null ? "" : e.getMessage();
        if (e instanceof Refus) return "l5;" + mot("faute") + mot(((Refus) e).quoi) + mot(message) + "nn";
        return "l5;" + mot("faute") + mot(e.getClass().getSimpleName()) + mot(message) + "n" + garder(e);
    }

    @SuppressWarnings("unchecked")
    public static void main(String[] arguments) throws Exception {
        System.setOut(new PrintStream(new OutputStream() {
            public void write(int o) { write(new byte[] {(byte) o}, 0, 1); }
            public void write(byte[] b, int i, int n) {
                if (n > 0) envoyer("l2;" + mot("ecrit") + "s" + Base64.getEncoder().encodeToString(Arrays.copyOfRange(b, i, i + n)) + ";");
            }
        }, true, "UTF-8"));
        System.setIn(new ByteArrayInputStream(new byte[0]));
        for (;;) envoyer(repondre((List<Object>) new Lecture(lireLigne()).valeur()));
    }
}
