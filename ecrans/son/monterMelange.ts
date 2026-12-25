// Les musiques posées sous la voix, telles que montage/son/poser_musique.py les fabrique : mêmes places, mêmes vitesses,
// mêmes volumes, mêmes fondus. Sert à l'écoute et à l'essai de fidélité (tests/ecran/fidelite.spec.ts).
import { BORD_S, finDe, gainA } from '../../../formats/mixage.mjs';
import { pistesEntendues, type Partie, type Piste } from '../../../formats/musique.mjs';

/** etire : le son est déjà à la vitesse de la partie, sa hauteur gardée. */
export type SonDePartie = { tampon: AudioBuffer; etire: boolean };
export type SonsDuMelange = {
	/** null pendant l'écoute : la vidéo joue elle-même sa voix. */
	voix: AudioBuffer | null; pistes: Piste[];
	/** null : ce son manque encore, sa partie se tait. */
	sonDe: (partie: Partie) => SonDePartie | null;
	/** L'instant de la vidéo où commence le son, et la durée de la vidéo. */
	depuis: number; dureeS: number;
	/** La vitesse de lecture de la vidéo, 1 d'ordinaire. */
	rythme?: number;
};
export type Melange = { demarrer(): void; arreter(): void; /** Les pistes ou leurs sons ont changé. */ regler(pistes: Piste[]): void; instant(): number };

// Assez court pour ne pas s'entendre, assez long pour ne pas claquer.
const LISSAGE_S = 0.01;
// La même grille pour toutes les parties : là où deux parties se relaient, leurs gains font toujours 1.
const GRILLE_S = 0.005;

// ponytail: au-delà de 0 dB, une musique très forte peut saturer la sortie du navigateur ; le fichier, lui, a un limiteur.
export function monterMelange(contexte: BaseAudioContext, { voix, pistes: depart, sonDe, depuis, dureeS, rythme = 1 }: SonsDuMelange): Melange {
	let debut = 0;
	let groupe: { gain: GainNode; noeuds: AudioBufferSourceNode[] } | null = null;
	let sourceVoix: AudioBufferSourceNode | null = null;
	const instant = () => depuis + (contexte.currentTime - debut) * rythme;

	function couper(): void {
		if (groupe === null) return;
		const { gain, noeuds } = groupe;
		groupe = null;
		const maintenant = contexte.currentTime;
		gain.gain.cancelScheduledValues(maintenant);
		gain.gain.setValueAtTime(1, maintenant);
		gain.gain.linearRampToValueAtTime(0, maintenant + LISSAGE_S);
		for (const noeud of noeuds) noeud.stop(maintenant + LISSAGE_S);
		setTimeout(() => gain.disconnect(), LISSAGE_S * 4000);
	}
	function jouer(pistes: Piste[], reprise: boolean): void {
		couper();
		const maintenant = contexte.currentTime;
		const ici = instant();
		const gain = contexte.createGain();
		gain.connect(contexte.destination);
		if (reprise) { gain.gain.setValueAtTime(0, maintenant); gain.gain.linearRampToValueAtTime(1, maintenant + LISSAGE_S); }
		groupe = { gain, noeuds: [] };
		for (const { parties } of pistesEntendues(pistes)) {
			const posees = parties.map((partie) => {
				const son = sonDe(partie);
				const dureeMorceauS = son === null ? Infinity : son.tampon.duration * (son.etire ? partie.vitesse : 1);
				return { ...partie, son, finS: finDe(partie, dureeMorceauS, dureeS) };
			});
			for (const [rang, { son, debutS, finS, departS, vitesse }] of posees.entries()) {
				if (son === null || finS <= debutS || finS + BORD_S <= ici) continue;
				const de = Math.max(0, Math.floor((debutS - ici) / GRILLE_S));
				const pas = Math.max(1, Math.ceil((finS + BORD_S - ici) / GRILLE_S) - de);
				const courbe = Float32Array.from({ length: pas + 1 }, (_, i) => gainA(posees, rang, ici + (de + i) * GRILLE_S));
				const volume = contexte.createGain();
				volume.gain.value = 0;
				volume.gain.setValueCurveAtTime(courbe, maintenant + (de * GRILLE_S) / rythme, (pas * GRILLE_S) / rythme);
				volume.connect(gain);
				const noeud = contexte.createBufferSource();
				// Dans un son étiré, une seconde de vidéo est une seconde de son ; sinon, le son avance à sa vitesse.
				const allure = son.etire ? 1 : vitesse;
				noeud.buffer = son.tampon;
				noeud.playbackRate.value = allure * rythme;
				noeud.connect(volume);
				noeud.start(maintenant + Math.max(0, debutS - ici) / rythme, (son.etire ? departS / vitesse : departS) + Math.max(0, ici - debutS) * allure);
				noeud.stop(maintenant + (finS + BORD_S - ici) / rythme);
				groupe.noeuds.push(noeud);
			}
		}
	}
	return {
		instant,
		demarrer: () => {
			debut = contexte.currentTime;
			jouer(depart, depuis > 0);
			if (voix === null) return;
			sourceVoix = contexte.createBufferSource();
			sourceVoix.buffer = voix;
			sourceVoix.playbackRate.value = rythme;
			sourceVoix.connect(contexte.destination);
			sourceVoix.start(contexte.currentTime, depuis);
		},
		arreter: () => { couper(); sourceVoix?.stop(); sourceVoix = null; },
		regler: (pistes) => jouer(pistes, true),
	};
}
