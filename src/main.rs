use std::collections::HashMap;

// ──────────────────────────────────────────────
// Exercice 1 — Analyse de texte avec itérateurs
// ──────────────────────────────────────────────

fn word_count(text: &str) -> usize {
    // split_whitespace() retourne un itérateur sur les mots
    // count() consomme l'itérateur en comptant les éléments
    text.split_whitespace().count()
}

fn longest_word(text: &str) -> &str {
    // max_by_key : consommateur qui garde l'élément avec la plus grande clé
    // La closure |w| w.len() dit "compare les mots par leur longueur"
    text.split_whitespace()
        .max_by_key(|w| w.len())
        .unwrap_or("")
}

fn word_frequencies(text: &str) -> HashMap<String, usize> {
    // fold : le couteau suisse des consommateurs
    // On part d'un HashMap vide, et pour chaque mot, on incrémente son compteur
    text.split_whitespace()
        .map(|w| w.to_lowercase()) // normalise en minuscules
        .fold(HashMap::new(), |mut map, word| {
            *map.entry(word).or_insert(0) += 1;
            map
        })
}

// ──────────────────────────────────────────────
// Exercice 2 — Itérateur Fibonacci
// ──────────────────────────────────────────────

struct Fibonacci {
    a: u64,
    b: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci { a: 0, b: 1 }
    }
}

// On implémente le trait Iterator pour notre struct
// Il suffit de définir next() : toutes les autres méthodes
// (map, filter, take, sum...) sont fournies gratuitement
impl Iterator for Fibonacci {
    type Item = u64; // chaque appel à next() produit un u64

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.a;
        self.a = self.b;
        self.b = current + self.b;
        Some(current) // un itérateur infini : jamais None
    }
}

// ──────────────────────────────────────────────
// Exercice 3 — FizzBuzz en chaîne d'itérateurs
// ──────────────────────────────────────────────

fn fizzbuzz(n: usize) -> Vec<String> {
    // (1..=n) : range inclusive, c'est déjà un itérateur
    // map : transforme chaque nombre en sa représentation FizzBuzz
    // collect : consomme l'itérateur et construit un Vec<String>
    (1..=n)
        .map(|i| match (i % 3, i % 5) {
            (0, 0) => String::from("FizzBuzz"),
            (0, _) => String::from("Fizz"),
            (_, 0) => String::from("Buzz"),
            _ => i.to_string(),
        })
        .collect()
}

// ──────────────────────────────────────────────

fn main() {
    // --- Exercice 1 ---
    let text = "le chat mange le poisson et le chat dort";

    println!("Texte : \"{text}\"");
    println!("Nombre de mots : {}", word_count(text));
    println!("Mot le plus long : {}", longest_word(text));

    println!("Fréquences :");
    // sorted : on collecte les paires dans un Vec pour les trier
    let mut freqs: Vec<_> = word_frequencies(text).into_iter().collect();
    freqs.sort_by(|a, b| b.1.cmp(&a.1)); // tri décroissant par fréquence
    for (word, count) in &freqs {
        println!("  {word:>10} → {count}");
    }

    println!("\n{}", "-".repeat(40));

    // --- Exercice 2 ---
    // take(10) : on ne prend que les 10 premiers (sinon c'est infini !)
    let fibs: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("Fibonacci (10 premiers) : {fibs:?}");

    // Grâce à Iterator, on peut chaîner librement :
    let sum: u64 = Fibonacci::new()
        .take(20)
        .filter(|n| n % 2 == 0) // que les pairs
        .sum();
    println!("Somme des Fibonacci pairs (20 premiers) : {sum}");

    println!("\n{}", "-".repeat(40));

    // --- Exercice 3 ---
    // for_each : consommateur qui applique une closure à chaque élément
    fizzbuzz(20)
        .iter()
        .enumerate()
        .for_each(|(i, s)| println!("{:>2} → {s}", i + 1));
}
