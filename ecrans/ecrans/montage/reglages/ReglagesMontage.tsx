// Les réglages du montage entier : son format, ses images par seconde, et ce qu'on voit là où un plan ne couvre pas tout.
import { Capsule } from '../../../composants/Capsule.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { CADENCES } from '../../../plateforme/contrat/bornes.ts';
import type { Fond } from '../../../plateforme/contrat/Fond.ts';
import type { FormatMontage } from '../../../plateforme/contrat/FormatMontage.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/reglagesMontage.ts';
import { PROPORTIONS, reglerFormat } from './regler.ts';
import type { Reglages } from './useReglages.ts';

function LigneMenu<Valeur extends string | number>({ nom, choix, valeur, texteDe, quand }: { nom: string; choix: readonly Valeur[]; valeur: Valeur; texteDe: (valeur: Valeur) => string; quand: (valeur: Valeur) => void }) {
	return (
		<div className="ligne-menu">
			<span>{fr(nom)}</span>
			<Menu nom={nom} texte={texteDe(valeur)} sections={[{ titre: nom, unSeul: true, entrees: choix.map((un) => ({ cle: String(un), texte: texteDe(un), coche: un === valeur, faire: () => quand(un) })) }]} />
		</div>
	);
}

export function ReglagesMontage({ format: { proportions, images_par_s, fond }, fige, reglages }: { format: FormatMontage; fige: boolean; reglages: Reglages }) {
	const changer = (changement: Partial<FormatMontage>) => reglages.faire('format', reglerFormat(changement));
	return (
		<fieldset disabled={fige}>
			<p className="petit discret" aria-hidden>{fr(T.FORMAT)}</p>
			<Capsule nom={T.FORMAT} choix={PROPORTIONS.map((une) => ({ valeur: une, texte: une }))} valeur={proportions} quand={(une) => changer({ proportions: une })} pleine />
			<LigneMenu nom={T.CADENCE} choix={CADENCES} valeur={images_par_s} texteDe={String} quand={(une) => changer({ images_par_s: une })} />
			<LigneMenu<Fond> nom={T.FOND} choix={['noir', 'blanc']} valeur={fond} texteDe={(un) => T.FONDS[un]} quand={(un) => changer({ fond: un })} />
		</fieldset>
	);
}
