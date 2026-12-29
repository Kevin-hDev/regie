// Les six styles de départ du volet Textes. Les couleurs sont celles du texte posé dans la vidéo, pas celles de l'appli.
import type { StyleTexte } from '../../plateforme/contrat/StyleTexte.ts';
import * as T from '../../textes/montageDessus.ts';

const BASE: StyleTexte = { police: 'inter', gras: true, taille: 96, couleur: '#ffffff', contour: null, fond: null, alignement: 'centre', largeur: 0.86 };

export const STYLES_DE_TEXTE: { cle: string; nom: string; style: StyleTexte }[] = [
	{ cle: 'titre', nom: T.TITRE, style: BASE },
	{ cle: 'phrase', nom: T.PHRASE, style: { ...BASE, gras: false, taille: 56 } },
	{ cle: 'etiquette', nom: T.ETIQUETTE, style: { ...BASE, taille: 48, fond: { couleur: '#c2185b', opacite: 1 } } },
	{ cle: 'contour', nom: T.STYLE_CONTOUR, style: { ...BASE, taille: 80, contour: { couleur: '#000000', epaisseur: 0.12 } } },
	{ cle: 'surligne', nom: T.SURLIGNE, style: { ...BASE, taille: 56, couleur: '#1c1c1e', fond: { couleur: '#f2b632', opacite: 1 } } },
	{ cle: 'machine', nom: T.MACHINE, style: { ...BASE, police: 'jetbrains-mono', gras: false, taille: 52 } },
];
