<?php
// Hôte PHP de Feron : classes et fonctions de PHP ou de Composer.
error_reporting(E_ALL);
set_error_handler(function ($n, $m, $f, $l) {
    if (!(error_reporting() & $n)) return false;
    if ($n & (E_DEPRECATED | E_USER_DEPRECATED | E_NOTICE | E_USER_NOTICE)) return true;
    throw new ErrorException($m, 0, $n, $f, $l);
});
class FeronRefus extends Exception { public $genre; function __construct($g, $m) { parent::__construct($m); $this->genre = $g; } }
class FeronErreur extends Exception { public $rang; function __construct($m, $r) { parent::__construct($m); $this->rang = $r; } }
class FeronNom { public $nom; public $genre; function __construct($g, $n) { $this->genre = $g; $this->nom = $n; } }
class FeronLecteur { public $suite; public $debut = true; function __construct($s) { $this->suite = $s; } }
class FeronFonction { public $rang; function __construct($r) { $this->rang = $r; }
    function __invoke(...$v) { return feron_appel($this->rang, $v); } }
$O = []; $N = []; $S = 1; $F = [];
$LANGAGE = new FeronNom('langage', 'PHP');

function feron_envoyer($t) { fwrite(STDOUT, "\x01F$t\n"); fflush(STDOUT); }
function feron_mot($t) { return 's' . base64_encode((string)$t) . ';'; }
function feron_garder($o) {
    global $O, $N, $S;
    $cle = spl_object_id($o);
    if (!isset($N[$cle])) { $N[$cle] = $S++; $O[$N[$cle]] = [$o, 0]; }
    $O[$N[$cle]][1]++;
    return $N[$cle];
}
function feron_rendre($n) {
    global $O, $N;
    if (isset($O[$n]) && --$O[$n][1] <= 0) { unset($N[spl_object_id($O[$n][0])]); unset($O[$n]); }
}
function feron_genre($o) {
    if ($o instanceof FeronNom) return $o->genre;
    return $o instanceof Closure ? 'fonction' : get_class($o);
}
function feron_coder($v) {
    if ($v === null) return 'n';
    if (is_bool($v)) return $v ? 't' : 'f';
    if (is_int($v)) return "i$v;";
    if (is_float($v)) return 'd' . (is_nan($v) ? 'NaN' : (is_infinite($v) ? ($v < 0 ? '-Infinity' : 'Infinity') : var_export($v, true))) . ';';
    if (is_string($v)) return feron_mot($v);
    if (is_array($v)) {
        $liste = $v === [] || array_keys($v) === range(0, count($v) - 1);
        $t = ($liste ? 'l' : 'm') . count($v) . ';';
        foreach ($v as $c => $x) $t .= ($liste ? '' : feron_coder($c)) . feron_coder($x);
        return $t;
    }
    if ($v instanceof FeronFonction) return "c{$v->rang};";
    if (is_object($v)) return 'o' . feron_garder($v) . ';' . substr(feron_mot(feron_genre($v)), 1);
    throw new FeronRefus('type', 'une ressource de PHP ne sort pas de PHP');
}
function feron_decoder($t, &$i) {
    global $O, $F, $LANGAGE;
    $g = $t[$i++];
    if ($g === 'n') return null;
    if ($g === 't') return true;
    if ($g === 'f') return false;
    $fin = strpos($t, ';', $i); $c = substr($t, $i, $fin - $i); $i = $fin + 1;
    switch ($g) {
        case 'i': if ((string)(int)$c !== $c) throw new FeronRefus('type', 'cet entier est trop grand pour PHP'); return (int)$c;
        case 'd': return $c === 'NaN' ? NAN : ($c === 'Infinity' ? INF : ($c === '-Infinity' ? -INF : (float)$c));
        case 'e': throw new FeronRefus('type', "un nombre exact n'existe pas en PHP ; donnez décimal(x) ou texte(x)");
        case 's': return base64_decode($c);
        case 'l': $l = []; for ($k = 0; $k < (int)$c; $k++) $l[] = feron_decoder($t, $i); return $l;
        case 'm': $m = []; for ($k = 0; $k < (int)$c; $k++) { $q = feron_decoder($t, $i); $m[$q] = feron_decoder($t, $i); } return $m;
        case 'r': return $c === '0' ? $LANGAGE : $O[(int)$c][0];
        case 'c': return $F[$c] ?? ($F[$c] = new FeronFonction($c));
    }
    throw new Exception('message illisible');
}
function feron_lire() {
    $t = fgets(STDIN);
    if ($t === false) exit(0);
    $i = 0;
    return feron_decoder(rtrim($t, "\n"), $i);
}
function feron_appel($rang, $v) {
    feron_envoyer('l3;' . feron_mot('appel') . "c$rang;" . feron_coder(array_values($v)));
    while (true) {
        $m = feron_lire();
        if ($m[0] === 'rendu') return $m[1];
        if ($m[0] === 'faute') throw new FeronErreur($m[1], $m[2]);
        feron_envoyer(feron_repondre($m));
    }
}
function feron_repondre($m) {
    try {
        $quoi = array_shift($m);
        foreach (array_shift($m) as $n) feron_rendre($n);
        return 'l2;' . feron_mot('rendu') . feron_coder(feron_traiter($quoi, $m));
    } catch (Throwable $e) {
        $genre = $e instanceof FeronRefus ? $e->genre : get_class($e);
        $origine = $e instanceof FeronErreur ? "i{$e->rang};" : 'n';
        $objet = $e instanceof FeronRefus || $e instanceof FeronErreur ? 'n' : feron_coder($e);
        return 'l5;' . feron_mot('faute') . feron_mot($genre) . feron_mot($e->getMessage()) . $origine . $objet;
    }
}
function feron_charger($nom) {
    if (is_file($nom)) { $r = require_once $nom; return $r === 1 ? null : $r; }
    $n = strtr($nom, './', '\\\\');
    if (class_exists($n) || interface_exists($n) || trait_exists($n) || enum_exists($n)) return new FeronNom('classe', $n);
    if (function_exists($n)) return new FeronNom('fonction', $n);
    if (defined($n)) return constant($n);
    throw new FeronRefus('import', "PHP ne connaît pas « $nom » ; une bibliothèque de Composer s'installe avec « feron installer composer:auteur/nom »");
}
function feron_appeler($f, $v, $nommes) {
    $v = $v + [];
    foreach ($nommes as $c => $x) $v[$c] = $x;
    if ($f instanceof FeronNom) { $n = $f->nom; return $f->genre === 'classe' ? new $n(...$v) : $n(...$v); }
    if (!is_callable($f)) throw new FeronRefus('type', 'un objet ' . feron_genre($f) . " de PHP ne s'appelle pas");
    return $f(...$v);
}
function feron_attribut($o, $nom) {
    if ($o instanceof FeronNom) {
        if ($o->genre === 'langage') return $nom === 'charger' ? Closure::fromCallable('feron_charger') : feron_charger($nom);
        $n = $o->nom;
        if ($o->genre === 'classe') {
            if (defined("$n::$nom")) return constant("$n::$nom");
            if (property_exists($n, $nom) && (new ReflectionProperty($n, $nom))->isStatic()) return $n::$$nom;
            if (is_callable([$n, $nom])) return Closure::fromCallable([$n, $nom]);
        }
    } elseif (method_exists($o, $nom) && is_callable([$o, $nom])) return Closure::fromCallable([$o, $nom]);
    elseif (property_exists($o, $nom) || isset($o->$nom) || method_exists($o, '__get')) return $o->$nom;
    throw new FeronRefus('attribut', 'un objet ' . feron_genre($o) . " de PHP n'a pas « $nom »");
}
function feron_traiter($quoi, $v) {
    switch ($quoi) {
        case 'bonjour': return PHP_VERSION;
        case 'charger': return feron_charger($v[0]);
        case 'depuis': return feron_charger($v[0] === '' ? $v[1] : "$v[0].$v[1]");
        case 'attribut': return feron_attribut($v[0], $v[1]);
        case 'changer': $v[0]->{$v[1]} = $v[2]; return null;
        case 'retirer': unset($v[0]->{$v[1]}); return null;
        case 'appeler': return feron_appeler($v[0], $v[1], $v[2]);
        case 'methode':
            if (!($v[0] instanceof FeronNom) && is_callable([$v[0], $v[1]])) {
                foreach ($v[3] as $c => $x) $v[2][$c] = $x;
                return $v[0]->{$v[1]}(...$v[2]);
            }
            return feron_appeler(feron_attribut($v[0], $v[1]), $v[2], $v[3]);
        case 'element': return $v[0][$v[1]];
        case 'changer_element': $o = $v[0]; $o[$v[1]] = $v[2]; return null;
        case 'retirer_element': $o = $v[0]; unset($o[$v[1]]); return null;
        case 'calculer': throw new FeronRefus('type', "« $v[0] » ne s'emploie pas avec un objet de PHP");
        case 'comparer':
            [$op, $a, $b] = $v;
            switch ($op) {
                case '==': return is_object($a) && is_object($b) ? $a == $b : $a === $b;
                case '!=': return is_object($a) && is_object($b) ? $a != $b : $a !== $b;
                case '<': return $a < $b; case '<=': return $a <= $b;
                case '>': return $a > $b; case '>=': return $a >= $b;
            }
            foreach ($b as $x) if ($x == $a) return true;
            return false;
        case 'vrai': return $v[0] instanceof Countable ? count($v[0]) > 0 : true;
        case 'texte':
            $o = $v[0];
            if ($o instanceof FeronNom) return $o->genre === 'langage' ? '<PHP>' : "<{$o->genre} {$o->nom} de PHP>";
            if ($o instanceof Throwable) return get_class($o) . ' : ' . $o->getMessage();
            return method_exists($o, '__toString') ? (string)$o : '<' . feron_genre($o) . ' de PHP>';
        case 'longueur': return count($v[0]);
        case 'paires': return $v[0] instanceof Traversable ? iterator_to_array($v[0]) : get_object_vars($v[0]);
        case 'est_un': return $v[1] instanceof FeronNom && is_a($v[0], $v[1]->nom);
        case 'iterer':
            $o = $v[0];
            while ($o instanceof IteratorAggregate) $o = $o->getIterator();
            if (!($o instanceof Iterator)) throw new FeronRefus('type', 'un objet ' . feron_genre($o) . ' de PHP ne se parcourt pas');
            return new FeronLecteur($o);
        case 'suivant':
            $l = $v[0];
            if ($l->debut) { $l->suite->rewind(); $l->debut = false; } else $l->suite->next();
            return $l->suite->valid() ? [$l->suite->current()] : [];
        case 'attendre':
            if (method_exists($v[0], 'wait')) return $v[0]->wait();
            throw new FeronRefus('type', "cet objet de PHP ne s'attend pas");
        case 'fermer': if (method_exists($v[0], 'close')) $v[0]->close(); return null;
    }
    throw new Exception("demande inconnue : $quoi");
}
ob_start(function ($t) { if ($t !== '') feron_envoyer('l2;' . feron_mot('ecrit') . feron_mot($t)); return ''; }, 1);
for ($d = getenv('FERON_RACINE') ?: getcwd(); ; $d = dirname($d)) {
    if (is_file("$d/vendor/autoload.php")) { require_once "$d/vendor/autoload.php"; break; }
    if ($d === dirname($d)) break;
}
while (true) feron_envoyer(feron_repondre(feron_lire()));
