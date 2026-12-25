// Une image lâchée sur la fenêtre pendant que le volet Couverture est ouvert est pour lui, pas pour l'ajout de vidéos.
// Seul le nom trie ici ; Régie, elle, reconnaît l'image à son contenu.
const IMAGE = /\.(jpe?g|png|webp)$/i;
export const VOLET = 'volet-couverture';
export const imageSeule = (lieux: string[]): string | null => (lieux.length === 1 && IMAGE.test(lieux[0]) ? lieux[0] : null);
export const pourLaCouverture = (lieux: string[]): boolean => imageSeule(lieux) !== null && document.querySelector(`.${VOLET}`) !== null;
