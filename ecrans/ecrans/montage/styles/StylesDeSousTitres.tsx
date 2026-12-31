// Les styles prêts des sous-titres. Un clic habille tous ceux du montage, et ⌘Z les rend comme avant.
import { useMemo } from 'react';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/stylesPrets.ts';
import type { EtatMontage } from '../useMontage.ts';
import { GrilleDeStyles } from './GrilleDeStyles.tsx';
import { mettreLeStyle, styleEnCours, STYLES_DE_SOUS_TITRES } from './stylesDeSousTitres.ts';
import { vignetteDeSousTitres } from './vignettes.ts';

export function StylesDeSousTitres({ montage }: { montage: EtatMontage }) {
	const { montage: { sous_titres }, lecture_seule: fige } = montage.vu;
	const vignettes = useMemo(() => STYLES_DE_SOUS_TITRES.map((un) => ({ cle: un.cle, nom: T.SOUS_TITRES_PRETS[un.cle], dit: T.mettreCe(fr(T.SOUS_TITRES_PRETS[un.cle])), vignette: vignetteDeSousTitres(un, fr(T.EXEMPLE_PHRASE)) })), []);
	const enCours = styleEnCours(sous_titres);
	const mettre = (cle: string) => montage.faire('sous_titres', [mettreLeStyle(STYLES_DE_SOUS_TITRES.find((un) => un.cle === cle)!, montage.actuel().montage.sous_titres)]);
	return <GrilleDeStyles familles={[{ cle: 'tous', styles: vignettes.map((une) => ({ ...une, choisi: une.cle === enCours })) }]} fige={fige} quand={mettre} />;
}
