// Ce que la feuille dit avant l'export : ce qui manquera à la vidéo, et ce qui empêche de la faire.
import { dureeDe, dureeMesuree, finDesPlans, mediaDe } from '../../../montage/temps.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { MontageVu } from '../../../plateforme/contrat/MontageVu.ts';
import * as T from '../../../textes/exportMontage.ts';
import { horloge } from '../../../textes/temps.ts';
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

/** Une voix ou un texte continue après la dernière image : le reste se voit sur fond noir. Une seule image d'écart ne se voit pas. */
function fondNoir(montage: Montage): string | null {
	const finS = finDesPlans(montage);
	if (finS === 0) return T.SANS_IMAGE;
	return dureeDe(montage, dureeMesuree(montage)) > finS + 1.5 / montage.format.images_par_s ? T.fondNoirDes(horloge(finS)) : null;
}

/** Sans rien bloquer. */
export function avertissements({ montage }: MontageVu): string[] {
	const [muettes, noir] = [coupees(montage), fondNoir(montage)];
	return [...(muettes.length > 0 ? [T.pistesCoupees(muettes)] : []), ...(noir === null ? [] : [noir])];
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
