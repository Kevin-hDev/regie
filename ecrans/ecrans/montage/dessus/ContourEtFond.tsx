import { Groupe } from '../../../composants/Groupe.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { ARRONDI_FOND, ARRONDI_FOND_MAX, CONTOUR_TEXTE_MAX, MARGE_FOND, MARGE_FOND_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { FondTexte } from '../../../plateforme/contrat/FondTexte.ts';
import * as E from '../../../textes/effetsTexte.ts';
import * as T from '../../../textes/montageDessus.ts';
import { Couleur } from './Couleur.tsx';
import { EnPart } from './EnPart.tsx';
import type { Pour, PourUnStyle } from './reglerDessus.ts';

const CONTOUR_DE_DEPART = { couleur: '#000000', epaisseur: 0.12 };
const FOND_DE_DEPART = { couleur: '#000000', opacite: 0.6 };

export function ContourEtFond({ style: { contour, fond }, essayer, poser }: PourUnStyle) {
	return (
		<Groupe nom={E.CONTOUR_ET_FOND} memoire="montage-contour-fond">
			<Interrupteur nom={T.CONTOUR} valeur={contour !== null} quand={(mis) => poser({ contour: mis ? CONTOUR_DE_DEPART : null })} />
			{contour && (
				<>
					<Couleur nom={T.COULEUR_CONTOUR} valeur={contour.couleur} quand={(couleur) => poser({ contour: { ...contour, couleur } })} />
					<EnPart nom={T.EPAISSEUR} valeur={contour.epaisseur} max={CONTOUR_TEXTE_MAX} quand={(epaisseur) => essayer({ contour: { ...contour, epaisseur } })} />
				</>
			)}
			<Interrupteur nom={T.FOND} valeur={fond !== null} quand={(mis) => poser({ fond: mis ? FOND_DE_DEPART : null })} />
			{fond && <Fond fond={fond} essayer={(change) => essayer({ fond: { ...fond, ...change } })} poser={(change) => poser({ fond: { ...fond, ...change } })} />}
		</Groupe>
	);
}

function Fond({ fond: { couleur, opacite, arrondi = ARRONDI_FOND, marge = MARGE_FOND, par_ligne = false }, essayer, poser }: Pour<FondTexte> & { fond: FondTexte }) {
	return (
		<>
			<Couleur nom={T.COULEUR_FOND} valeur={couleur} quand={(voulue) => poser({ couleur: voulue })} />
			<EnPart nom={T.OPACITE_FOND} valeur={opacite} max={1} quand={(voulue) => essayer({ opacite: voulue })} />
			<EnPart nom={E.COINS_DU_FOND} valeur={arrondi} max={ARRONDI_FOND_MAX} quand={(voulu) => essayer({ arrondi: voulu })} />
			<EnPart nom={E.MARGE_DU_FOND} valeur={marge} max={MARGE_FOND_MAX} quand={(voulue) => essayer({ marge: voulue })} />
			<Interrupteur nom={E.FOND_PAR_LIGNE} valeur={par_ligne} quand={(voulu) => poser({ par_ligne: voulu })} />
		</>
	);
}
