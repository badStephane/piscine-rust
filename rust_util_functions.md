# Fonctions Utiles en Rust pour le Traitement de String, Number, et Vector

## Chaînes de caractères (String)

### Création et Conversion
- `String::new()`: Crée une nouvelle chaîne de caractères vide.
- `String::from("texte")`: Crée une chaîne de caractères à partir d'un littéral de chaîne.
- `to_string()`: Convertit divers types en une chaîne de caractères.

### Manipulation
- `push(char)`: Ajoute un caractère à la fin de la chaîne.
- `push_str(&str)`: Ajoute une tranche de chaîne (slice) à la fin de la chaîne.
- `insert(index, char)`: Insère un caractère à une position spécifique.
- `insert_str(index, &str)`: Insère une tranche de chaîne à une position spécifique.

### Transformation
- `to_uppercase()`: Convertit la chaîne en majuscules.
- `to_lowercase()`: Convertit la chaîne en minuscules.
- `trim()`: Supprime les espaces de début et de fin.
- `replace(&str, &str)`: Remplace toutes les occurrences d'une sous-chaîne par une autre.

### Interrogation
- `contains(&str)`: Vérifie si la chaîne contient une sous-chaîne.
- `starts_with(&str)`: Vérifie si la chaîne commence par une sous-chaîne.
- `ends_with(&str)`: Vérifie si la chaîne se termine par une sous-chaîne.
- `len()`: Retourne la longueur de la chaîne en bytes.

### Indexation et Découpage
- `split_whitespace()`: Découpe la chaîne en segments en utilisant les espaces comme séparateurs.
- `split(&str)`: Découpe la chaîne en segments en utilisant une sous-chaîne comme séparateur.
- `chars()`: Retourne un itérateur sur les caractères de la chaîne.

## Nombres (Number)

### Conversion
- `parse::<T>()`: Convertit une chaîne de caractères en un nombre de type `T`.
- `to_string()`: Convertit un nombre en une chaîne de caractères.

### Opérations Arithmétiques
- Les opérations standard comme `+`, `-`, `*`, `/`, `%` sont disponibles pour les types numériques.

### Comparaison
- Les opérations de comparaison comme `<`, `>`, `<=`, `>=`, `==`, `!=` sont disponibles pour les types numériques.

### Utilitaires
- `abs()`: Retourne la valeur absolue.
- `powi(i32)`: Élève à une puissance entière.
- `sqrt()`: Calcule la racine carrée.

## Vecteurs (Vector)

### Création et Conversion
- `Vec::new()`: Crée un nouveau vecteur vide.
- `vec![éléments]`: Crée un vecteur avec les éléments spécifiés.

### Manipulation
- `push(valeur)`: Ajoute une valeur à la fin du vecteur.
- `pop()`: Retire et retourne la dernière valeur du vecteur.
- `insert(index, valeur)`: Insère une valeur à une position spécifique.
- `remove(index)`: Retire et retourne l'élément à la position spécifiée.

### Accès
- `get(index)`: Retourne une référence optionnelle à l'élément à la position spécifiée.
- `len()`: Retourne le nombre d'éléments dans le vecteur.

### Interrogation et Transformation
- `contains(&valeur)`: Vérifie si le vecteur contient une valeur.
- `sort()`: Trie les éléments du vecteur.
- `reverse()`: Inverse l'ordre des éléments du vecteur.

### Itération
- `iter()`: Retourne un itérateur sur les références aux éléments.
- `iter_mut()`: Retourne un itérateur sur les références mutables aux éléments.
- `into_iter()`: Consomme le vecteur et retourne un itérateur possédant les éléments.

## Exemples d'Utilisation

```rust
// Manipulation de String
let mut s = String::from("Hello");
s.push(' ');
s.push_str("world!");
println!("{}", s); // Hello world!

// Conversion de String en nombre
let num: i32 = "42".parse().unwrap();
println!("{}", num); // 42

// Manipulation de Vec
let mut v = vec![1, 2, 3];
v.push(4);
v.remove(0);
println!("{:?}", v); // [2, 3, 4]
