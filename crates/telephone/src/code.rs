//! Le code à scanner : un code QR d'une seule taille, version 4, correction L, un seul bloc d'octets. L'adresse de l'envoi y tient toujours.
//! Écrit ici parce qu'aucun paquet n'est disponible hors ligne ; les cas que l'appli ne rencontre pas n'y sont pas.

const COTE: usize = 33;
const DONNEES: usize = 80;
const CORRECTION: usize = 20;
/// Le genre et la longueur prennent douze bits, la fin quatre.
const TEXTE_MAX: usize = DONNEES - 2;

type Grille = [[bool; COTE]; COTE];

/// Une ligne par rangée, `1` pour un carré noir, sans marge. `None` au-delà de 78 octets.
pub fn code(texte: &str) -> Option<Vec<String>> {
    let suite = octets(texte.as_bytes())?;
    let (fixes, base) = reperes();
    let grille = (0..8).map(|masque| remplir(&suite, &fixes, base, masque)).min_by_key(defauts)?;
    Some(grille.iter().map(|rangee| rangee.iter().map(|&noir| if noir { '1' } else { '0' }).collect()).collect())
}

fn octets(texte: &[u8]) -> Option<Vec<u8>> {
    let longueur = u8::try_from(texte.len()).ok().filter(|_| texte.len() <= TEXTE_MAX)?;
    // Quatre bits « octets », huit de longueur, le texte, quatre de fin : tout est décalé d'un demi-octet.
    let mut suite = vec![0x40 | longueur >> 4, longueur << 4];
    for octet in texte {
        if let Some(dernier) = suite.last_mut() {
            *dernier |= octet >> 4;
        }
        suite.push(octet << 4);
    }
    suite.extend([0xEC, 0x11].iter().cycle().take(DONNEES - suite.len()));
    suite.extend(correction(&suite));
    Some(suite)
}

/// Le produit dans le corps à 256 éléments des codes QR.
fn fois(a: u8, b: u8) -> u8 {
    (0..8).rev().fold(0, |produit, i| (produit << 1) ^ if produit & 0x80 != 0 { 0x1D } else { 0 } ^ if b >> i & 1 != 0 { a } else { 0 })
}

/// Reed-Solomon : le reste de la division par le polynôme dont les racines sont les vingt premières puissances de 2.
fn correction(donnees: &[u8]) -> [u8; CORRECTION] {
    let mut diviseur = [0; CORRECTION];
    diviseur[CORRECTION - 1] = 1;
    let mut racine = 1;
    for _ in 0..CORRECTION {
        for i in 0..CORRECTION {
            diviseur[i] = fois(diviseur[i], racine) ^ diviseur.get(i + 1).unwrap_or(&0);
        }
        racine = fois(racine, 2);
    }
    let mut reste = [0; CORRECTION];
    for octet in donnees {
        let tete = octet ^ reste[0];
        reste.rotate_left(1);
        reste[CORRECTION - 1] = 0;
        reste.iter_mut().zip(diviseur).for_each(|(r, d)| *r ^= fois(d, tete));
    }
    reste
}

/// Les carrés qui ne portent pas de texte, et leur couleur.
fn reperes() -> (Grille, Grille) {
    let (mut fixes, mut base) = ([[false; COTE]; COTE], [[false; COTE]; COTE]);
    for y in 0..COTE {
        for x in 0..COTE {
            // Les trois grands repères et leur bord blanc, la place du format comprise, puis le petit repère.
            let coin = [(3, 3), (COTE - 4, 3), (3, COTE - 4)].iter().map(|&(cx, cy)| x.abs_diff(cx).max(y.abs_diff(cy))).min().unwrap_or(COTE);
            let petit = x.abs_diff(26).max(y.abs_diff(26));
            let format = (x == 8 && (y <= 8 || y >= COTE - 8)) || (y == 8 && (x <= 8 || x >= COTE - 8));
            fixes[y][x] = coin <= 4 || petit <= 2 || format || x == 6 || y == 6;
            base[y][x] = match (coin, petit) {
                (0..=4, _) => coin != 2 && coin != 4,
                (_, 0..=2) => petit != 1,
                _ => !format && (x == 6 && y % 2 == 0 || y == 6 && x % 2 == 0),
            };
        }
    }
    base[COTE - 8][8] = true;
    (fixes, base)
}

fn masque_noir(masque: u32, x: usize, y: usize) -> bool {
    0 == match masque {
        0 => (x + y) % 2,
        1 => y % 2,
        2 => x % 3,
        3 => (x + y) % 3,
        4 => (x / 3 + y / 2) % 2,
        5 => x * y % 2 + x * y % 3,
        6 => (x * y % 2 + x * y % 3) % 2,
        _ => ((x + y) % 2 + x * y % 3) % 2,
    }
}

fn remplir(suite: &[u8], fixes: &Grille, mut grille: Grille, masque: u32) -> Grille {
    let mut bits = suite.iter().flat_map(|octet| (0..8).rev().map(move |i| octet >> i & 1 != 0));
    // Deux colonnes à la fois, de droite à gauche, une fois vers le haut, une fois vers le bas ; la colonne 6 est sautée.
    for (tour, droite) in (0..COTE / 2).map(|t| (t, COTE - 1 - 2 * t)).map(|(t, d)| (t, if d <= 6 { d - 1 } else { d })) {
        for pas in 0..COTE {
            let y = if tour % 2 == 0 { COTE - 1 - pas } else { pas };
            for x in [droite, droite - 1] {
                if !fixes[y][x] {
                    grille[y][x] = bits.next().unwrap_or(false) ^ masque_noir(masque, x, y);
                }
            }
        }
    }
    // Le format : correction L et numéro du masque, protégés par leur propre code, écrits deux fois.
    let genre = 0b01 << 3 | masque;
    let reste = (0..10).fold(genre, |r, _| (r << 1) ^ ((r >> 9) * 0x537));
    let format = (genre << 10 | reste) ^ 0x5412;
    for i in 0..15 {
        let noir = format >> i & 1 != 0;
        let (x, y) = match i { 0..=5 => (8, i), 6 => (8, 7), 7 => (8, 8), 8 => (7, 8), _ => (14 - i, 8) };
        grille[y][x] = noir;
        let (x, y) = if i < 8 { (COTE - 1 - i, 8) } else { (8, COTE - 15 + i) };
        grille[y][x] = noir;
    }
    grille
}

/// Ce qui gêne un lecteur, selon les quatre règles de la norme : le masque qui en a le moins est gardé.
fn defauts(grille: &Grille) -> usize {
    const FAUX_REPERE: [bool; 11] = [true, false, true, true, true, false, true, false, false, false, false];
    let debout: Grille = std::array::from_fn(|x| std::array::from_fn(|y| grille[y][x]));
    let mut total = 0;
    for ligne in grille.iter().chain(&debout) {
        total += ligne.chunk_by(|a, b| a == b).filter(|suite| suite.len() >= 5).map(|suite| suite.len() - 2).sum::<usize>();
        total += 40 * ligne.windows(11).filter(|f| f.iter().eq(&FAUX_REPERE) || f.iter().rev().eq(&FAUX_REPERE)).count();
    }
    let blocs = grille.windows(2).flat_map(|r| (1..COTE).map(move |x| [r[0][x - 1], r[0][x], r[1][x - 1], r[1][x]]));
    total += 3 * blocs.filter(|b| b.iter().all(|c| *c == b[0])).count();
    let noirs = grille.iter().flatten().filter(|c| **c).count();
    total + (100 * noirs / (COTE * COTE)).abs_diff(50) / 5 * 10
}
