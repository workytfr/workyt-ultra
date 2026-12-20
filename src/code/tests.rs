//! Tests du moteur « Code ».

use super::*;

/// Exécute et renvoie la sortie ; échoue si le programme produit une erreur.
fn out(src: &str) -> String {
    let r = run(src, &[]);
    if let Some(e) = &r.error {
        panic!(
            "erreur inattendue : {}\n--- programme ---\n{src}",
            e.message
        );
    }
    r.output
}

fn out_in(src: &str, inputs: &[&str]) -> String {
    let v: Vec<String> = inputs.iter().map(|s| s.to_string()).collect();
    let r = run(src, &v);
    if let Some(e) = &r.error {
        panic!("erreur inattendue : {}", e.message);
    }
    r.output
}

/// Exécute et renvoie l'erreur ; échoue s'il n'y en a pas.
fn err(src: &str) -> CodeError {
    match run(src, &[]).error {
        Some(e) => e,
        None => panic!("une erreur était attendue pour :\n{src}"),
    }
}

fn err_has(src: &str, line: usize, needle: &str) {
    let e = err(src);
    assert!(
        e.message.contains(needle),
        "message « {} » ne contient pas « {needle} »",
        e.message
    );
    assert_eq!(e.line, line, "mauvaise ligne pour « {} »", e.message);
    assert!(
        !e.message.contains("interne"),
        "erreur interne : {}",
        e.message
    );
}

// --- bases ----------------------------------------------------------------

#[test]
fn print_et_operateurs() {
    assert_eq!(
        out("print(1 + 2 * 3, 7 // 2, 7 % 3, -7 // 2, -7 % 3, 2 ** 10, 7 / 2)"),
        "7 3 1 -4 2 1024 3.5\n"
    );
    assert_eq!(
        out("print(2 ** -1, 10 / 5, -2 ** 2, (-2) ** 2)"),
        "0.5 2.0 -4 4\n"
    );
    assert_eq!(out("print(7.5 // 2, -7.5 % 2, True + 1)"), "3.0 0.5 2\n");
}

#[test]
fn affichage_des_decimaux() {
    assert_eq!(
        out("print(0.1 + 0.2, 1.0, 1e20, 2.5e-7, 3.0 * 2, -0.0, 1/3)"),
        "0.30000000000000004 1.0 1e+20 2.5e-07 6.0 -0.0 0.3333333333333333\n"
    );
}

#[test]
fn print_sep_end() {
    assert_eq!(
        out("print(1, 2, 3, sep='-', end='!')\nprint()\nprint('a', end='')\nprint('b')"),
        "1-2-3!\nab\n"
    );
}

#[test]
fn chaines_et_methodes() {
    let src = r#"s = "Bonjour le monde"
print(s.upper(), s.lower())
print(s.split())
print("a,b,,c".split(","))
print("-".join(["x", "y", "z"]))
print("  hé  ".strip() + "|")
print(s.replace("o", "0"), s.find("le"), s.count("o"))
print(s[0], s[-1], s[1:4], s[::-1], s[:3], len(s))
print("abc" * 3, "ab" in "cabd", s.startswith("Bon"))
print("42".isdigit(), "x".isalpha(), "élève".capitalize(), "le chat".title())
print('l\'école', "tab\tici")
print(repr("l'a"), repr('dit "x"'))"#;
    assert_eq!(
        out(src),
        "BONJOUR LE MONDE bonjour le monde\n['Bonjour', 'le', 'monde']\n['a', 'b', '', 'c']\nx-y-z\nhé|\nB0nj0ur le m0nde 8 3\nB e onj ednom el ruojnoB Bon 16\nabcabcabc True True\nTrue True Élève Le Chat\nl'école tab\tici\n\"l'a\" 'dit \"x\"'\n"
    );
}

#[test]
fn chaines_triples_et_concatenation() {
    assert_eq!(
        out("s = \"\"\"ligne1\nligne2\"\"\"\nprint(s)\nprint('a' 'b')"),
        "ligne1\nligne2\nab\n"
    );
}

#[test]
fn fstrings() {
    let src = r#"x = 3
y = 4
nom = "Ada"
p = 3.14159
print(f"{x} et {y+1}")
print(f"{p:.2f} | {x:>4} | {nom:<5}| {x:03d} | {0.25:.0%} | {1234567:,}")
print(f"{{accolades}} {nom!r} {x=} {[1, 2][1]}")
print(f"{'oui' if x > 2 else 'non'} {x*y:^7}|")"#;
    assert_eq!(
        out(src),
        "3 et 5\n3.14 |    3 | Ada  | 003 | 25% | 1,234,567\n{accolades} 'Ada' x=3 2\noui   12   |\n"
    );
}

#[test]
fn format_de_chaine() {
    assert_eq!(
        out("print('{} a {} ans'.format('Léa', 15), '{0}{0}'.format('a'), '{n:.1f}'.format(n=2.25))"),
        "Léa a 15 ans aa 2.2\n"
    );
}

#[test]
fn listes() {
    let src = r#"l = [3, 1, 2]
l.append(5)
l.insert(0, 9)
print(l, len(l), l[0], l[-1], l[1:3])
print(l.pop(), l.pop(0), l)
l.sort()
print(l, sorted([3, 1, 2], reverse=True))
l.remove(2)
print(l, l.index(3), 3 in l, 7 not in l, l.count(1))
l.reverse()
print(l, [0] * 3, [1, 2] + [3])
m = l
m.append(10)
print(l)
l[0] = "x"
l += [4]
print(l, min([4, 2, 8]), max(4, 9, 1), sum([1, 2, 3]))
del l[0]
print(l, list("abc"), list(range(3)))"#;
    assert_eq!(
        out(src),
        "[9, 3, 1, 2, 5] 5 9 5 [3, 1]\n5 9 [3, 1, 2]\n[1, 2, 3] [3, 2, 1]\n[1, 3] 1 True True 1\n[3, 1] [0, 0, 0] [1, 2, 3]\n[3, 1, 10]\n['x', 1, 10, 4] 2 9 6\n[1, 10, 4] ['a', 'b', 'c'] [0, 1, 2]\n"
    );
}

#[test]
fn tuples_et_affectations() {
    let src = r#"a, b = 1, 2
a, b = b, a
print(a, b)
t = (1, 2, 3)
print(t, t[1], len(t), (5,), ())
x = y = 0
x += 5; y -= 2
n = 10
n *= 3
n //= 4
n %= 5
n **= 3
f = 7
f /= 2
print(x, y, n, f)
for i, c in enumerate("ab"):
    print(i, c)
for p, q in zip([1, 2], "xy"):
    print(p, q)"#;
    assert_eq!(
        out(src),
        "2 1\n(1, 2, 3) 2 3 (5,) ()\n5 -2 8 3.5\n0 a\n1 b\n1 x\n2 y\n"
    );
}

#[test]
fn dictionnaires() {
    let src = r#"d = {"a": 1, "b": 2}
d["c"] = 3
d["a"] += 10
print(d, len(d), d["b"], "a" in d, d.get("z"), d.get("z", 0))
print(d.keys(), d.values(), d.items())
for k in d:
    print(k, end=" ")
print()
for k, v in d.items():
    print(k, v)
print(d.pop("b"), d)
del d["a"]
print(d, {1: "un", 1.0: "bis"})"#;
    assert_eq!(
        out(src),
        "{'a': 11, 'b': 2, 'c': 3} 3 2 True None 0\n['a', 'b', 'c'] [11, 2, 3] [('a', 11), ('b', 2), ('c', 3)]\na b c \na 11\nb 2\nc 3\n2 {'a': 11, 'c': 3}\n{'c': 3} {1: 'bis'}\n"
    );
}

#[test]
fn comprehensions() {
    let src = r#"x = "garde"
print([x * x for x in range(5)])
print([x for x in range(10) if x % 3 == 0])
print([(i, j) for i in range(2) for j in range(2)])
print({c: ord(c) for c in "ab"})
print(sum(k for k in range(4)))
print(x)"#;
    assert_eq!(
        out(src),
        "[0, 1, 4, 9, 16]\n[0, 3, 6, 9]\n[(0, 0), (0, 1), (1, 0), (1, 1)]\n{'a': 97, 'b': 98}\n6\ngarde\n"
    );
}

#[test]
fn conditions() {
    let src = r#"for n in [-5, 0, 7]:
    if n < 0:
        print("négatif")
    elif n == 0:
        print("nul")
    else:
        print("positif")
x = 3
print(1 < x < 5, 1 < x > 5, x == 3 != 4)
print(True and False, True or False, not True, 0 or "défaut", 2 and 3)
print(None is None, x is not None)
if x: print("une ligne")"#;
    assert_eq!(
        out(src),
        "négatif\nnul\npositif\nTrue False True\nFalse True False défaut 3\nTrue True\nune ligne\n"
    );
}

#[test]
fn boucles() {
    let src = r#"i = 0
while i < 10:
    i += 1
    if i % 2 == 0:
        continue
    if i > 7:
        break
    print(i, end=" ")
print()
for i in range(10, 0, -3):
    print(i, end=" ")
print()
for c in "ok":
    print(c)
for x in [1, 2]:
    for y in [3, 4]:
        if y == 4:
            break
        print(x, y)
for i in range(3):
    pass"#;
    assert_eq!(out(src), "1 3 5 7 \n10 7 4 1 \no\nk\n1 3\n2 3\n");
}

#[test]
fn fonctions() {
    let src = r#"def aire(l, h=2):
    return l * h

def rien():
    pass

def deux():
    return 1, 2

print(aire(3), aire(3, 4), aire(h=5, l=2), rien())
a, b = deux()
print(a, b)

compteur = 0
def incremente():
    global compteur
    compteur += 1

incremente()
incremente()
print(compteur)

def fact(n):
    if n <= 1:
        return 1
    return n * fact(n - 1)

def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)

print(fact(20), fib(20))
print(type(fact), aire)"#;
    assert_eq!(
        out(src),
        "6 12 10 None\n1 2\n2\n2432902008176640000 6765\n<class 'function'> <function aire>\n"
    );
}

#[test]
fn recursion_profonde_autorisee() {
    assert_eq!(
        out("def s(n):\n    if n == 0:\n        return 0\n    return n + s(n - 1)\nprint(s(900))"),
        "405450\n"
    );
}

#[test]
fn fonctions_natives() {
    let src = r#"print(int("42"), int(3.9), int(-3.9), float("2.5"), str(12) + "!", int("ff", 16))
print(abs(-4), abs(-2.5), round(2.5), round(3.5), round(3.14159, 2), round(7))
print(type(3), type(2.0), type("a"), type([]), type({}), type(None), type(True))
print(len("héllo"), len([1, 2]), len({}), len(range(5)))
print(min("b", "a"), max([1.5, 2]), sorted("cab"), list(reversed([1, 2, 3])))
print(chr(65), ord("a"), pow(2, 10), pow(3, 4, 5), divmod(17, 5), bool(""), bool([0]))
print(isinstance(3, int), isinstance("a", (int, float)), type(3) == int)
print(range(5), list(range(2, 10, 3)), range(10)[2], tuple([1, 2]), dict([("a", 1)]))"#;
    assert_eq!(
        out(src),
        "42 3 -3 2.5 12! 255\n4 2.5 2 4 3.14 7\n<class 'int'> <class 'float'> <class 'str'> <class 'list'> <class 'dict'> <class 'NoneType'> <class 'bool'>\n5 2 0 5\na 2 ['a', 'b', 'c'] [3, 2, 1]\nA 97 1024 1 (3, 2) False True\nTrue False True\nrange(0, 5) [2, 5, 8] 2 (1, 2) {'a': 1}\n"
    );
}

#[test]
fn module_math() {
    let src = r#"import math
from math import sqrt, pi
print(math.sqrt(16), sqrt(2), round(pi, 5), math.floor(2.7), math.ceil(2.1), math.gcd(12, 18))
print(math.fabs(-3), math.factorial(5), round(math.cos(0), 3), math.exp(0), math.log(math.e), math.log(8, 2))
print(round(math.degrees(math.pi), 1), math.isqrt(17), math.log10(1000))"#;
    assert_eq!(
        out(src),
        "4.0 1.4142135623730951 3.14159 2 3 6\n3.0 120 1.0 1.0 1.0 3.0\n180.0 4 3.0\n"
    );
    assert_eq!(
        out("from math import *\nprint(floor(e), round(tau, 2))"),
        "2 6.28\n"
    );
    assert_eq!(out("import math as m\nprint(m.sqrt(9))"), "3.0\n");
}

#[test]
fn module_random_reproductible() {
    let src = r#"import random
random.seed(42)
a = [random.randint(1, 6) for _ in range(20)]
random.seed(42)
b = [random.randint(1, 6) for _ in range(20)]
print(a == b, min(a) >= 1, max(a) <= 6)
x = random.random()
print(0 <= x < 1, random.choice(["pile"]), 5 <= random.uniform(5, 6) <= 6, random.randrange(3, 4))
l = list(range(10))
random.shuffle(l)
print(sorted(l) == list(range(10)))"#;
    assert_eq!(out(src), "True True True\nTrue pile True 3\nTrue\n");
    // Toutes les faces finissent par sortir.
    assert_eq!(
        out("from random import randint\nvus = {randint(1, 6): 1 for i in range(500)}\nprint(sorted(vus))"),
        "[1, 2, 3, 4, 5, 6]\n"
    );
}

#[test]
fn saisies() {
    assert_eq!(
        out_in("n = int(input('Âge ? '))\nprint(n + 1)", &["15"]),
        "Âge ? 15\n16\n"
    );
    assert_eq!(
        out_in("a = input()\nb = input()\nprint(b, a)", &["x", "y"]),
        "x\ny\ny x\n"
    );
    err_has(
        "print('début')\nx = input('Nombre ? ')",
        2,
        "aucune valeur n'a été fournie",
    );
    let r = run("print('début')\nx = input()", &[]);
    assert_eq!(r.output, "début\n");
}

// --- garde-fous -----------------------------------------------------------

#[test]
fn boucle_infinie_arretee() {
    let r = run("x = 0\nwhile True:\n    x += 1", &[]);
    let e = r.error.expect("erreur attendue");
    assert!(
        e.message
            .contains("Le programme tourne trop longtemps (boucle infinie ?)"),
        "{}",
        e.message
    );
    assert!(r.steps > MAX_STEPS);
    let e = err("for i in range(10**15):\n    pass");
    assert!(e.message.contains("trop longtemps"));
    let e = err("l = [1]\nfor x in l:\n    l.append(x)");
    assert!(
        e.message.contains("trop longtemps") || e.message.contains("trop grande"),
        "{}",
        e.message
    );
}

#[test]
fn recursion_infinie_arretee() {
    err_has(
        "def f(n):\n    return f(n + 1)\nf(0)",
        2,
        "récursion infinie",
    );
}

#[test]
fn sortie_trop_longue() {
    let r = run("while True:\n    print('bla bla bla bla')", &[]);
    assert!(r.error.unwrap().message.contains("sortie est trop longue"));
    assert!(r.output.len() <= MAX_OUTPUT && r.output.len() > 1000);
}

#[test]
fn grosses_allocations_bornees() {
    assert!(err("s = 'a' * 10**12").message.contains("trop long"));
    assert!(err("l = [0] * 10**12").message.contains("trop grande"));
    assert!(err("s = 'ab'\nwhile True:\n    s = s + s")
        .message
        .contains("trop"));
    assert!(err("l = list(range(10**10))")
        .message
        .contains("trop grand"));
}

#[test]
fn depassement_entier() {
    err_has("x = 2 ** 62\ny = x * 4", 2, "trop grand");
    err_has("print(2 ** 64)", 1, "trop grand");
    assert_eq!(
        out("print(2 ** 62, 1 ** 10**12, (-1) ** 10**12 + 0)"),
        "4611686018427387904 1 1\n"
    );
    err_has("x = 99999999999999999999", 1, "trop grand");
}

#[test]
fn structures_tres_imbriquees_sans_plantage() {
    // Une liste imbriquée 300 000 fois : affichage tronqué, libération sans récursion.
    let r = run("a = []\nfor i in range(300000):\n    a = [a]\nprint(len(a))\nb = str(a)\nprint(len(b) > 100)", &[]);
    assert!(r.error.is_none(), "{:?}", r.error);
    assert_eq!(r.output, "1\nTrue\n");
    assert_eq!(
        out("l = [1]\nl.append(l)\nprint(l, l == l)"),
        "[1, [...]] True\n"
    );
    let e = err(&format!("x = {}1{}", "(".repeat(5000), ")".repeat(5000)));
    assert!(e.message.contains("trop"));
    let e = err(&format!("x = 1{}", " + 1".repeat(5000)));
    assert!(e.message.contains("trop"));
}

// --- messages d'erreur ------------------------------------------------------

#[test]
fn erreur_variable_inconnue() {
    let e = err("a = 1\nb = 2\nprint(x)");
    assert_eq!(
        e.message,
        "Ligne 3 : la variable « x » n'existe pas (as-tu oublié de lui donner une valeur ?)"
    );
    assert_eq!(e.line, 3);
    err_has("Print('a')", 1, "voulais-tu écrire « print »");
    err_has("x = sqrt(2)", 1, "from math import sqrt");
    err_has("forward(10)", 1, "from turtle import forward");
}

#[test]
fn erreur_deux_points() {
    let e = err("x = 1\ny = 2\nz = 3\nw = 4\nif x > 3\n    print(x)");
    assert_eq!(e.message, "Ligne 5 : il manque « : » à la fin du if");
    err_has(
        "for i in range(3)\n    print(i)",
        1,
        "il manque « : » à la fin du for",
    );
    err_has("def f()\n    pass", 1, "il manque « : » à la fin du def");
    err_has("x = 3\nif x = 3:\n    pass", 2, "« == »");
    err_has("if True:\n    pass\nelse if False:\n    pass", 3, "elif");
}

#[test]
fn erreurs_indentation() {
    let e = err("if True:\n        x = 1\n    y = 2");
    assert!(
        e.message.starts_with("Ligne 3 : indentation incohérente"),
        "{}",
        e.message
    );
    err_has("x = 1\n    y = 2", 2, "indentation inattendue");
    err_has("if True:\nprint(1)", 2, "doit être indenté");
    err_has("while True:", 1, "doit être indenté");
    err_has("x = 1\nelse:\n    pass", 2, "sans « if »");
}

#[test]
fn erreurs_execution() {
    err_has("a = 1\nb = 0\nprint(a / b)", 3, "division par zéro");
    err_has("print(5 // 0)", 1, "division par zéro");
    err_has("print(5 % 0.0)", 1, "division par zéro");
    err_has("l = [1, 2, 3]\nprint(l[3])", 2, "indice hors de la liste");
    err_has("l = []\nl.pop()", 2, "la liste est vide");
    err_has("print('abc'[10])", 1, "indice hors de la chaîne");
    err_has("x = 'âge : ' + 15", 1, "str(...)");
    err_has("x = input\nn = '3' * 2 - 1", 2, "int(input");
    err_has("d = {'a': 1}\nprint(d['b'])", 2, "la clé 'b' n'existe pas");
    err_has("int('abc')", 1, "impossible de convertir « abc »");
    err_has("float('3,5')", 1, "avec un point");
    err_has("int('3.5')", 1, "float(...)");
    err_has(
        "from math import sqrt\nsqrt(-1)",
        2,
        "racine carrée d'un nombre négatif",
    );
    err_has("import numpy", 1, "n'est pas disponible");
    err_has("x = 3\nx(2)", 2, "n'est pas une fonction");
    err_has("for i in 5:\n    pass", 1, "for i in range(n)");
    err_has("s = 'abc'\ns[0] = 'x'", 2, "pas modifiables");
    err_has("print(1 < 'a')", 1, "impossible de comparer");
    err_has(
        "def f(a, b):\n    return a\nf(1)",
        3,
        "il manque l'argument « b »",
    );
    err_has(
        "def f(a):\n    return a\nf(1, 2)",
        3,
        "attend 1 argument(s)",
    );
    err_has("len(5)", 1, "len() ne s'applique pas");
    err_has("a, b = [1, 2, 3]", 1, "répartir 3 valeur(s) dans 2");
    err_has(
        "assert 1 == 2, 'raté'",
        1,
        "assertion est fausse (assert) : raté",
    );
    err_has("x = [1].nimporte", 1, "n'a pas d'attribut");
    err_has(
        "total = 0\ndef ajoute():\n    total = total + 1\najoute()",
        3,
        "global total",
    );
    err_has("d = {[1]: 2}", 1, "ne peut pas servir de clé");
    err_has("print([1, 2][::0])", 1, "pas d'une tranche");
}

#[test]
fn erreurs_syntaxe() {
    err_has("print('bonjour)", 1, "non fermée");
    err_has("print('a'\nx = 2", 1, "jamais fermé");
    err_has("x = (1, 2]", 1, "ne correspond pas");
    err_has("x = 1)", 1, "en trop");
    err_has("x = ", 1, "expression incomplète");
    err_has("print 'a'", 1, "print(...)");
    err_has("x = 3x", 1, "3*x");
    err_has("break", 1, "dans une boucle");
    err_has("return 3", 1, "dans une fonction");
    err_has("class A:\n    pass", 1, "n'est pas pris en charge");
    err_has("x = lambda y: y", 1, "n'est pas pris en charge");
    err_has("3 = x", 1, "nom de variable");
    err_has("f(x) = 3", 1, "appel de fonction");
    err_has("x = «a»", 1, "guillemets droits");
    err_has("for i range(3):\n    pass", 1, "il manque « in »");
    err_has("s = {1, 2}", 1, "ensembles");
    err_has("x = f'{'", 1, "non fermée");
    err_has("x = 1 if True", 1, "il manque « else »");
}

// --- tortue -------------------------------------------------------------------

#[test]
fn tortue_carre() {
    let r = run(
        "from turtle import *\nfor i in range(4):\n    forward(100)\n    left(90)",
        &[],
    );
    assert!(r.error.is_none());
    assert_eq!(r.turtle.len(), 4);
    let s = r.turtle[1];
    assert_eq!(s.from, [100.0, 0.0]);
    assert!((s.to[0] - 100.0).abs() < 1e-3 && (s.to[1] - 100.0).abs() < 1e-3);
    let last = r.turtle[3].to;
    assert!(last[0].abs() < 1e-3 && last[1].abs() < 1e-3);
}

#[test]
fn tortue_alias_couleurs_et_stylo() {
    let src = r##"import turtle
t = turtle.Turtle()
t.speed(0)
turtle.couleur("rouge")
turtle.epaisseur(4)
turtle.avance(50)
turtle.leve_stylo()
turtle.goto(0, 50)
turtle.pose_stylo()
turtle.color(0, 0, 1.0)
turtle.tourne_droite(90)
turtle.recule(10)
t.color("#00ff00")
t.goto((10, 10))
turtle.width(2)
turtle.home()
print(turtle.position(), turtle.heading())"##;
    let r = run(src, &[]);
    assert!(r.error.is_none(), "{:?}", r.error);
    let t = &r.turtle;
    assert_eq!(t.len(), 4);
    assert_eq!((t[0].color, t[0].width), (0xff0000, 4.0));
    assert_eq!(t[1].color, 0x0000ff);
    assert_eq!(t[1].from, [0.0, 50.0]);
    assert!((t[1].to[1] - 60.0).abs() < 1e-3);
    assert_eq!((t[2].color, t[2].to), (0x00ff00, [10.0, 10.0]));
    assert_eq!((t[3].width, t[3].to), (2.0, [0.0, 0.0]));
    assert_eq!(r.output, "(0.0, 0.0) 0.0\n");
}

#[test]
fn tortue_cercle_ferme() {
    let r = run("from turtle import *\ncircle(50)", &[]);
    assert!(r.turtle.len() > 10);
    let (a, b) = (r.turtle[0].from, r.turtle.last().unwrap().to);
    assert!((a[0] - b[0]).abs() < 1e-2 && (a[1] - b[1]).abs() < 1e-2);
    // Le cercle part vers le haut (centre à gauche de la tortue).
    let maxy = r.turtle.iter().map(|s| s.to[1]).fold(f32::MIN, f32::max);
    assert!((maxy - 100.0).abs() < 1.0);
    err_has(
        "from turtle import *\ncolor('chartreuse fluo')",
        2,
        "couleur « chartreuse fluo » inconnue",
    );
}

#[test]
fn tortue_svg() {
    let r = run(
        exemples()
            .iter()
            .find(|e| e.0 == "Tortue : étoile")
            .unwrap()
            .1,
        &[],
    );
    assert_eq!(r.turtle.len(), 5);
    assert_eq!(r.turtle[0].color, 0xffa500);
    let svg = turtle_svg(&r.turtle, 400.0);
    assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    assert!(svg.contains("fill=\"#ffffff\"") && svg.contains("stroke=\"#ffa500\""));
    assert_eq!(svg.matches("<polyline").count(), 1);
    assert!(svg.contains("width=\"400\""));
    let vide = turtle_svg(&[], 200.0);
    assert!(vide.contains("<rect") && !vide.contains("polyline"));
}

// --- coloration ---------------------------------------------------------------

#[test]
fn coloration() {
    let src = "def carre(x):  # commentaire\n    return x ** 2 + len(\"a\") + f'{x}' + 3.5\nprint(carre(2))";
    let h = highlight(src);
    let tok = |t: &str| {
        h.iter()
            .find(|(r, _)| &src[r.clone()] == t)
            .map(|(_, k)| *k)
    };
    assert_eq!(tok("def"), Some(Tok::Keyword));
    assert_eq!(tok("carre"), Some(Tok::Function));
    assert_eq!(tok("x"), Some(Tok::Ident));
    assert_eq!(tok("# commentaire"), Some(Tok::Comment));
    assert_eq!(tok("return"), Some(Tok::Keyword));
    assert_eq!(tok("len"), Some(Tok::Builtin));
    assert_eq!(tok("\"a\""), Some(Tok::String));
    assert_eq!(tok("f'{x}'"), Some(Tok::String));
    assert_eq!(tok("3.5"), Some(Tok::Number));
    assert_eq!(tok("**"), Some(Tok::Operator));
    assert_eq!(tok("print"), Some(Tok::Builtin));
    // Tolérant au code incomplet, plages toujours valides.
    for s in ["x = 'pas fermé", "\"\"\"doc", "é = 1e+", "# ", "f\"", "1."] {
        for (r, _) in highlight(s) {
            assert!(
                r.start < r.end
                    && r.end <= s.len()
                    && s.is_char_boundary(r.start)
                    && s.is_char_boundary(r.end)
            );
        }
    }
}

// --- exemples et robustesse ---------------------------------------------------

#[test]
fn exemples_fonctionnent() {
    let ex = exemples();
    for titre in [
        "Bonjour",
        "Table de multiplication",
        "Suite de Syracuse",
        "Fonction et racines du second degré",
        "Moyenne d'une liste",
        "Tortue : étoile",
        "Simulation d'un dé",
    ] {
        assert!(
            ex.iter().any(|e| e.0 == titre),
            "exemple manquant : {titre}"
        );
    }
    for (titre, code) in ex {
        let r = run(code, &[]);
        assert!(r.error.is_none(), "{titre} : {:?}", r.error);
    }
    assert!(out(ex[2].1).contains("Nombre d'étapes : 111"));
    assert!(out(ex[3].1).contains("Discriminant positif : [1.0, 2.0]"));
    assert!(out(ex[4].1).contains("Moyenne : 13.50"));
}

#[test]
fn fuzz_entrees_tronquees() {
    for (_, code) in exemples() {
        let cuts: Vec<usize> = code.char_indices().map(|(i, _)| i).step_by(3).collect();
        for &k in &cuts {
            let r = run(&code[..k], &[]);
            if let Some(e) = r.error {
                assert!(
                    !e.message.contains("interne"),
                    "panique sur :\n{}",
                    &code[..k]
                );
            }
        }
    }
}

#[test]
fn fuzz_code_bancal() {
    let bouts = [
        "(", ")", "[", "]", "{", "}", ":", "=", "==", "+", "-", "*", "**", "/", "//", "%", ",",
        ".", "if", "else", "elif", "for", "in", "while", "def", "return", "x", "1", "2.5", "'a'",
        "f'{x}'", "\n", "\n    ", "not", "and", "lambda", "[1,2]", "print", "len", "range(3)",
        "import", "math", "from", "global", "del", "\t", "#", "\"\"\"", "\\", "1e", "is", "None",
        "True", "-1", "{1:2}", "x[0]", "x[1:]", "f(", "break", "pass", ";",
    ];
    let mut seed: u64 = 12345;
    for _ in 0..2000 {
        let mut src = String::new();
        for _ in 0..12 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            src.push_str(bouts[(seed >> 33) as usize % bouts.len()]);
            src.push(' ');
        }
        let r = run(&src, &[]);
        if let Some(e) = r.error {
            assert!(!e.message.contains("interne"), "panique sur : {src:?}");
            assert!(!e.message.is_empty());
        }
    }
}
