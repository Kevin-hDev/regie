// Combien de mots un sous-titre montre à la fois, et ce qui distingue celui qui se dit.
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { MOTS_AFFICHES_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { AccentMot } from '../../../plateforme/contrat/AccentMot.ts';
import type { StyleSousTitres } from '../../../plateforme/contrat/StyleSousTitres.ts';
import { nombre } from '../../../textes/controle.ts';
import * as T from '../../../textes/effetsTexte.ts';
import { fr } from '../../../textes/francais.ts';
import { Couleur } from './Couleur.tsx';

const SANS_ACCENT: AccentMot = { couleur: null, cadre: null, agrandi: false, reste: false };
const [COULEUR_DE_DEPART, CADRE_DE_DEPART] = ['#f2b632', '#c2185b'];
const COMBIEN = [null, ...Array.from({ length: MOTS_AFFICHES_MAX }, (_, rang) => rang + 1)];

export function MotDit({ style: { accent = SANS_ACCENT, mots_affiches = null, fondu_mots = false }, poser }: { style: StyleSousTitres; poser: (change: Partial<StyleSousTitres>) => void }) {
	const accentuer = (change: Partial<AccentMot>) => poser({ accent: { ...accent, ...change } });
	const dire = (combien: number | null) => (combien === null ? T.TOUTE_LA_PHRASE : nombre(combien));
	return (
		<>
			<div className="ligne-menu">
				<span className="discret">{fr(T.MOTS_A_LA_FOIS)}</span>
				<Menu nom={T.MOTS_A_LA_FOIS} texte={dire(mots_affiches)} sections={[{ unSeul: true, entrees: COMBIEN.map((un) => ({ cle: String(un), texte: dire(un), coche: un === mots_affiches, faire: () => poser({ mots_affiches: un }) })) }]} />
			</div>
			<Interrupteur nom={T.FONDU_DES_MOTS} valeur={fondu_mots} quand={(voulu) => poser({ fondu_mots: voulu })} />
			<Interrupteur nom={T.COLORER_LE_MOT} valeur={accent.couleur !== null} quand={(mis) => accentuer({ couleur: mis ? COULEUR_DE_DEPART : null })} />
			{accent.couleur && <Couleur nom={T.COULEUR_DU_MOT} valeur={accent.couleur} quand={(couleur) => accentuer({ couleur })} />}
			<Interrupteur nom={T.CADRE_DU_MOT} valeur={accent.cadre !== null} quand={(mis) => accentuer({ cadre: mis ? CADRE_DE_DEPART : null })} />
			{accent.cadre && <Couleur nom={T.COULEUR_DU_CADRE} valeur={accent.cadre} quand={(cadre) => accentuer({ cadre })} />}
			<Interrupteur nom={T.GRANDIR_LE_MOT} valeur={accent.agrandi} quand={(agrandi) => accentuer({ agrandi })} />
			<Interrupteur nom={T.GARDER_LES_DITS} valeur={accent.reste} quand={(reste) => accentuer({ reste })} />
		</>
	);
}
