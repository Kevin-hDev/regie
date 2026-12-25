// Le temps des scènes : tout se calcule d'après la seconde, pour que deux fabrications donnent les mêmes images.
export const borne = (x, bas = 0, haut = 1) => Math.min(haut, Math.max(bas, x));
/** Où on en est, de 0 à 1, d'un mouvement qui commence à `debut` et dure `duree`. */
export const part = (t, debut, duree) => borne((t - debut) / duree);
export const doux = (x) => 1 - (1 - x) ** 3;
/** Dépasse un peu le but, puis y revient. */
export const elan = (x) => 1 + 2.7 * (x - 1) ** 3 + 1.7 * (x - 1) ** 2;
export const entre = (x, a, b) => a + (b - a) * x;
export const melange = (x, a, b) => `#${[1, 3, 5].map((i) => Math.round(entre(x, parseInt(a.slice(i, i + 2), 16), parseInt(b.slice(i, i + 2), 16))).toString(16).padStart(2, '0')).join('')}`;
