// Ce qu'un texte et les sous-titres règlent de la même façon : les lettres, ce qui les entoure, leur ombre et leur lueur.
import type { ReactNode } from 'react';
import { Curseur } from '../../../composants/Curseur.tsx';
import { Groupe } from '../../../composants/Groupe.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { INTERLETTRAGE_MAX, INTERLETTRAGE_MIN, TAILLE_TEXTE_MAX, TAILLE_TEXTE_MIN } from '../../../plateforme/contrat/bornes.ts';
import { nombre } from '../../../textes/controle.ts';
import * as E from '../../../textes/effetsTexte.ts';
import * as T from '../../../textes/montageDessus.ts';
import { ChoixPolice } from './ChoixPolice.tsx';
import { ContourEtFond } from './ContourEtFond.tsx';
import { Couleur } from './Couleur.tsx';
import { EnPart } from './EnPart.tsx';
import { OmbreEtLueur } from './OmbreEtLueur.tsx';
import type { PourUnStyle } from './reglerDessus.ts';

const DEGRADE_DE_DEPART = '#f2b632';

/** `children` : ce que ses lettres règlent en plus. */
export function AllureDuTexte({ style, essayer, poser, children }: PourUnStyle & { children?: ReactNode }) {
	const { police, taille, gras, majuscules = false, interlettrage = 0, couleur, degrade } = style;
	return (
		<>
			<Groupe nom={E.LETTRES} memoire="montage-lettres">
				<ChoixPolice valeur={police} quand={(voulue) => poser({ police: voulue })} />
				<Curseur nom={T.TAILLE} valeur={taille} min={TAILLE_TEXTE_MIN} max={TAILLE_TEXTE_MAX} pas={1} texte={nombre(Math.round(taille))} quand={(voulue) => essayer({ taille: voulue })} />
				<EnPart nom={E.ECART} valeur={interlettrage} min={INTERLETTRAGE_MIN} max={INTERLETTRAGE_MAX} quand={(voulu) => essayer({ interlettrage: voulu })} />
				<Interrupteur nom={T.GRAS} valeur={gras} quand={(voulu) => poser({ gras: voulu })} />
				<Interrupteur nom={E.MAJUSCULES} valeur={majuscules} quand={(voulues) => poser({ majuscules: voulues })} />
				{children}
				<Couleur nom={T.COULEUR} valeur={couleur} quand={(voulue) => poser({ couleur: voulue })} />
				<Interrupteur nom={E.DEGRADE} valeur={Boolean(degrade)} quand={(mis) => poser({ degrade: mis ? DEGRADE_DE_DEPART : null })} />
				{degrade && <Couleur nom={E.COULEUR_DU_BAS} valeur={degrade} quand={(voulue) => poser({ degrade: voulue })} />}
			</Groupe>
			<ContourEtFond style={style} essayer={essayer} poser={poser} />
			<OmbreEtLueur style={style} essayer={essayer} poser={poser} />
		</>
	);
}
