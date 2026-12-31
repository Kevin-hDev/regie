// Le fil qui dessine et code un export, à côté de la page. Aucun minuteur : fenêtre cachée, ils ralentissent. Il n'a pas `invoke` :
// la page parle au moteur pour lui.
import type { ExportEnCours } from '../../plateforme/contrat/ExportEnCours.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { chargerPolicesDe } from '../chargerPolices.ts';
import { peintre, type Peintre } from '../peintre.ts';
import { coder, EncodageImpossible, envoyerEntieres, type Sortie } from './encodeur.ts';
import { envoyer, type Envoi } from './envois.ts';
import { images } from './images.ts';
import { planche } from './planche.ts';

export type VersLeFil =
	/** `medias` et `adresse` : celles que rend la plateforme. `polices` : celles de l'utilisateur, par clé. */
	| { quoi: 'commencer'; export: ExportEnCours; medias: Record<Id, string>; polices?: Record<Id, string>; adresse: string; secours: boolean }
	| { quoi: 'arreter' };
export type DuFil = { quoi: 'fini'; images: number } | { quoi: 'secours' } | { quoi: 'panne'; raison: string };

/** Une vidéo noire se code sans rien envoyer pendant des minutes : le moteur croirait la page partie. */
const SIGNE_TOUTES_LES = 60;
/** Un encodeur qui lâche plus loin n'est pas un encodeur qui manque : tout refaire en secours prendrait trop longtemps. */
const ESSAI_IMAGES = 10;

let arrete = false;
const T: Record<string, number> = { image: 0, peindre: 0, ajouter: 0, debut: performance.now() };
(self as any).T = T;

/** `null` : arrêté, il n'y a rien à dire. */
async function dessiner({ export: voulu, medias, polices, adresse, secours }: Extract<VersLeFil, { quoi: 'commencer' }>): Promise<DuFil | null> {
	const envoi: Envoi = (place, image, octets) => envoyer(adresse, place, image, octets);
	let faites = 0;
	let [dessin, sortie]: [Peintre | null, Sortie | null] = [null, null];
	try {
		await chargerPolicesDe(voulu.montage, polices);
		if (voulu.instants) {
			const rendues = await planche(voulu, medias, envoi, () => arrete);
			return rendues === null ? null : { quoi: 'fini', images: rendues };
		}
		dessin = peintre(new OffscreenCanvas(voulu.largeur, voulu.hauteur));
		sortie = await (secours ? envoyerEntieres : coder)(dessin, voulu, envoi);
		T.pret = performance.now() - T.debut;
		let avant = performance.now();
		for await (const couches of images(voulu, medias)) {
			const a = performance.now(); T.image += a - avant;
			if (arrete) return null;
			dessin.peindre(voulu.montage.format.fond, couches);
			const b = performance.now(); T.peindre += b - a;
			await sortie.ajouter(faites);
			avant = performance.now(); T.ajouter += avant - b;
			faites += 1;
			if (faites % SIGNE_TOUTES_LES === 0) await envoi(0, faites, null);
		}
		await sortie.finir();
		T.fin = performance.now() - avant; T.total = performance.now() - T.debut;
		return { quoi: 'fini', images: faites, T } as any;
	} catch (cause) {
		if (arrete) return null;
		if (cause instanceof EncodageImpossible && !secours && faites < ESSAI_IMAGES) return { quoi: 'secours', cause: String(cause), apres: performance.now() - T.debut } as any;
		return { quoi: 'panne', raison: `image ${faites} : ${String(cause)}` };
	} finally {
		await sortie?.fermer();
		dessin?.fermer();
	}
}

self.onmessage = ({ data }: MessageEvent<VersLeFil>) => {
	if (data.quoi === 'arreter') { arrete = true; return; }
	void dessiner(data).then((rendu) => {
		if (rendu !== null) self.postMessage(rendu);
		self.close();
	});
};
