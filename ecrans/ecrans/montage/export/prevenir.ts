// Ce que la feuille dit avant l'export : ce qui manquera à la vidéo, et ce qui empêche de la faire.
import { dureeDe, dureeMesuree, instantDe, mediaDe } from '../../../montage/temps.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { MontageVu } from '../../../plateforme/contrat/MontageVu.ts';
import { finDe } from '../../../son/mixage.ts';
import * as T from '../../../textes/exportMontage.ts';
import { PISTES_SONS } from '../../../textes/pistesMontage.ts';
import { VIDEO } from '../../../textes/video.ts';
import { introuvable } from '../introuvable.ts';

const SORTES = ['voix', 'musique', 'bruitage'] as const;

/** Celles où il y avait quelque chose à entendre. */
function coupees(montage: Montage): string[] {
	const video = montage.plans_muets && montage.plans.some(({ media }) => mediaDe(montage, media)?.mesures.codec_son != null);
	return [...(video ? [VIDEO] : []), ...SORTES.flatMap((sorte) => {
		const siennes = montage.pistes.filter((piste) => piste.sorte === sorte);
		return siennes.flatMap(({ coupee, parties }, rang) => (coupee && parties.length > 0 ? [PISTES_SONS[sorte](rang + 1, siennes.length)] : []));
	})];
}

/** Ceux qui s'entendraient encore une image après la dernière. Une musique finit là avec son fondu : rien n'y manque. */
function tropLongs(montage: Montage): string[] {
	const dureeMedia = dureeMesuree(montage);
	const finS = dureeDe(montage, dureeMedia) + instantDe(1, montage.format.images_par_s);
	const sons = montage.pistes.flatMap(({ sorte, coupee, parties }) => (coupee || sorte === 'musique' ? [] : parties)).filter((son) => finDe(son, dureeMedia(son.morceau), Infinity) > finS);
	return [...new Set(sons.map(({ morceau }) => mediaDe(montage, morceau)!.nom))];
}

/** Sans rien bloquer. */
export function avertissements({ montage }: MontageVu): string[] {
	const [muettes, longs] = [coupees(montage), tropLongs(montage)];
	return [...(muettes.length > 0 ? [T.pistesCoupees(muettes)] : []), ...(longs.length > 0 ? [T.depasse(longs)] : [])];
}

/** Le moteur refuserait : autant le dire avant. Un fichier qui ne sert que sur une piste coupée ne manque pas. */
export function empechement({ montage, medias }: MontageVu): string | null {
	const servis = new Set([...montage.plans.map(({ media }) => media), ...montage.pistes.flatMap(({ coupee, parties }) => (coupee ? [] : parties.map(({ morceau }) => morceau)))]);
	for (const { id, nom } of montage.medias) {
		if (!servis.has(id)) continue;
		if (introuvable(medias[id])) return T.manque(nom);
		if (medias[id]?.fichier === 'dans_le_nuage') return T.enLigne(nom);
	}
	return null;
}
