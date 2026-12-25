// Ce qu'il faut savoir avant de poser la musique : ce qui l'empêche d'abord, puis ce que demandent les licences, puis ce qui s'entendra mal.
import type { ElementVu } from '../../../plateforme/contrat/ElementVu.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Piste } from '../../../plateforme/contrat/Piste.ts';
import * as T from '../../../textes/musique.ts';
import { motsDe, parGravite } from '../../bibliotheque/alertes.ts';
import { etendueDe, type Cadre } from '../pistes/montage.ts';

export type ASavoir = { cle: string; texte: string; /** Pourquoi la pose attend. */ empeche?: string; /** Le morceau des pistes à revoir. */ partie?: Id };
type Contenu = { pistes: Piste[]; /** Les morceaux entendus dans une vidéo qui a déjà sa musique. */ deja: Id[]; morceaux: ReadonlyMap<Id, ElementVu>; retires: Id[] };

/** Un silence entre deux morceaux est souvent voulu : seule compte la dernière fin. */
const FIN_TOLEREE_S = 0.1;

export function aSavoir({ pistes, deja, morceaux, retires }: Contenu, cadre: Cadre): ASavoir[] {
	const parties = pistes.flatMap((piste) => piste.parties);
	const ids = [...new Set([...parties.map(({ morceau }) => morceau), ...deja])];
	const dites: ASavoir[] = ids.flatMap((id): ASavoir[] => {
		const partie = parties.find(({ morceau }) => morceau === id)?.id;
		const element = retires.includes(id) ? undefined : morceaux.get(id);
		if (element === undefined) return [{ cle: id, texte: T.RETIRE, empeche: T.MORCEAU_MANQUANT, partie }];
		return parGravite(element.alertes).map((une) => ({ cle: `${id} ${une.type}`, texte: T.duMorceau(element.titre, motsDe(une).phrase), partie, ...(une.type === 'fichier_absent' && { empeche: T.MORCEAU_MANQUANT }) }));
	});
	if (parties.length > 0 && cadre.dureeS > 0) {
		const entendues = pistes.filter(({ coupee }) => !coupee).flatMap((piste) => piste.parties);
		const finS = Math.max(0, ...entendues.map((partie) => etendueDe(partie, cadre).fin));
		const tardive = parties.find(({ debut_s }) => debut_s >= cadre.dureeS);
		if (entendues.length === 0) dites.push({ cle: 'coupe', texte: T.TOUT_COUPE, empeche: T.RIEN_A_ENTENDRE });
		else if (finS < cadre.dureeS - FIN_TOLEREE_S) dites.push({ cle: 'fin', texte: T.finitAvant(finS) });
		if (tardive !== undefined) dites.push({ cle: 'tardive', texte: T.TARDIF, partie: tardive.id });
	}
	return [...dites.filter(({ empeche }) => empeche), ...dites.filter(({ empeche }) => !empeche)];
}
