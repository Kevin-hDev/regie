// Les textes prêts, par familles. Un clic pose le texte au trait de lecture, choisi, sa saisie prête.
import { useMemo } from 'react';
import type { Dessus } from '../../plateforme/contrat/Dessus.ts';
import { fr } from '../../textes/francais.ts';
import { TEXTE } from '../../textes/montageDessus.ts';
import * as T from '../../textes/stylesPrets.ts';
import { neuf } from './dessus/reglerDessus.ts';
import { aEcrire } from './dessus/SaisieDuTexte.tsx';
import { GrilleDeStyles, type Famille } from './styles/GrilleDeStyles.tsx';
import { STYLES_DE_TEXTE, type FamilleDeTextes } from './styles/stylesDeTexte.ts';
import { vignetteDeTexte } from './styles/vignettes.ts';
import type { EtatMontage } from './useMontage.ts';

const familles = (): Famille[] => (Object.keys(T.FAMILLES) as FamilleDeTextes[]).map((cle) => ({
	cle, nom: T.FAMILLES[cle],
	styles: STYLES_DE_TEXTE.filter(({ famille }) => famille === cle).map((un) => ({
		cle: un.cle, nom: T.TEXTES_PRETS[un.cle], dit: T.posCe(fr(T.TEXTES_PRETS[un.cle])), vignette: vignetteDeTexte(un, cle === 'chiffres' ? T.EXEMPLE_CHIFFRE : fr(T.EXEMPLE)),
	})),
}));

export function VoletTextes({ montage, instant }: { montage: EtatMontage; instant: () => number }) {
	const { lecture_seule: fige, montage: { format } } = montage.vu;
	const montrees = useMemo(familles, []);
	const poser = (cle: string) => {
		const { style, arrivee = 'aucune' } = STYLES_DE_TEXTE.find((un) => un.cle === cle)!;
		const dessus: Dessus = { ...neuf({ sorte: 'texte', texte: fr(TEXTE), style }, instant(), format.images_par_s), arrivee };
		montage.faire('texte', [{ quoi: 'poser_dessus', dessus, rang: null }]);
		montage.choisir(dessus.id);
		aEcrire();
	};
	return <div className="panneau"><div className="defile"><GrilleDeStyles familles={montrees} fige={fige} quand={poser} /></div></div>;
}
