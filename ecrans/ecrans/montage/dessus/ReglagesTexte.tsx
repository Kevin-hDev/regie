// L'allure d'un texte : ce qui est écrit, en quelle police, de quelle couleur, avec quel contour et quel fond.
import { AlignCenter, AlignLeft, AlignRight } from 'lucide-react';
import { Capsule } from '../../../composants/Capsule.tsx';
import { Curseur } from '../../../composants/Curseur.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { CONTOUR_TEXTE_MAX, TAILLE_TEXTE_MAX, TAILLE_TEXTE_MIN, TEXTE_MONTAGE_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import type { StyleTexte } from '../../../plateforme/contrat/StyleTexte.ts';
import { nombre } from '../../../textes/controle.ts';
import * as T from '../../../textes/montageDessus.ts';
import { pourCent } from '../../../textes/reglagesMontage.ts';
import type { Reglages } from '../reglages/useReglages.ts';
import type { EtatMontage } from '../useMontage.ts';
import { ChoixPolice } from './ChoixPolice.tsx';
import { Couleur } from './Couleur.tsx';
import { reglerDessus, reglerStyle } from './reglerDessus.ts';
import { SaisieDuTexte } from './SaisieDuTexte.tsx';

const CONTOUR_DE_DEPART = { couleur: '#000000', epaisseur: 0.12 };
const FOND_DE_DEPART = { couleur: '#000000', opacite: 0.6 };
const ICONES = { gauche: AlignLeft, centre: AlignCenter, droite: AlignRight };

/** Ce qu'un texte et les sous-titres règlent de la même façon. */
export function AllureDuTexte({ style: { police, taille, contour, fond }, essayer, poser }: { style: StyleTexte; essayer: (change: Partial<StyleTexte>) => void; poser: (change: Partial<StyleTexte>) => void }) {
	return (
		<>
			<ChoixPolice valeur={police} quand={(voulue) => poser({ police: voulue })} />
			<Curseur nom={T.TAILLE} valeur={taille} min={TAILLE_TEXTE_MIN} max={TAILLE_TEXTE_MAX} pas={1} texte={nombre(Math.round(taille))} quand={(voulue) => essayer({ taille: voulue })} />
			<Interrupteur nom={T.CONTOUR} valeur={contour !== null} quand={(mis) => poser({ contour: mis ? CONTOUR_DE_DEPART : null })} />
			{contour && (
				<>
					<Couleur nom={T.COULEUR_CONTOUR} valeur={contour.couleur} quand={(couleur) => poser({ contour: { ...contour, couleur } })} />
					<Curseur nom={T.EPAISSEUR} valeur={contour.epaisseur} min={0} max={CONTOUR_TEXTE_MAX} pas={0.01} texte={pourCent(contour.epaisseur)} quand={(epaisseur) => essayer({ contour: { ...contour, epaisseur } })} />
				</>
			)}
			<Interrupteur nom={T.FOND} valeur={fond !== null} quand={(mis) => poser({ fond: mis ? FOND_DE_DEPART : null })} />
			{fond && (
				<>
					<Couleur nom={T.COULEUR_FOND} valeur={fond.couleur} quand={(couleur) => poser({ fond: { ...fond, couleur } })} />
					<Curseur nom={T.OPACITE_FOND} valeur={fond.opacite} min={0} max={1} pas={0.01} texte={pourCent(fond.opacite)} quand={(opacite) => essayer({ fond: { ...fond, opacite } })} />
				</>
			)}
		</>
	);
}

export function ReglagesTexte({ dessus: { id, contenu }, montage, reglages }: { dessus: Dessus; montage: EtatMontage; reglages: Reglages }) {
	if (contenu.sorte !== 'texte') return null;
	const { style, texte } = contenu;
	const essayer = (change: Partial<StyleTexte>) => reglages.essayer('texte', reglerStyle(id, change));
	const poser = (change: Partial<StyleTexte>) => reglages.faire('texte', reglerStyle(id, change));
	return (
		<>
			<SaisieDuTexte key={id} montage={montage} nom={T.TEXTE} valeur={texte} max={TEXTE_MONTAGE_CARACTERES} geste="texte" videPermis={false}
				calcul={(voulu) => reglerDessus(id, ({ contenu: ici }) => (ici.sorte === 'texte' ? { contenu: { ...ici, texte: voulu } } : {}))} />
			<AllureDuTexte style={style} essayer={essayer} poser={poser} />
			<Interrupteur nom={T.GRAS} valeur={style.gras} quand={(gras) => poser({ gras })} />
			<Capsule nom={T.ALIGNEMENT} choix={(['gauche', 'centre', 'droite'] as const).map((un) => ({ valeur: un, texte: T.ALIGNEMENTS[un], icone: ICONES[un] }))} valeur={style.alignement} quand={(alignement) => poser({ alignement })} pleine />
			<Couleur nom={T.COULEUR} valeur={style.couleur} quand={(couleur) => poser({ couleur })} />
		</>
	);
}
