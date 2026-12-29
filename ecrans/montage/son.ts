// Le son d'un montage : celui des plans, ramené à des parties comme celles des pistes, puis le tout joué seconde par seconde.
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { MontageVu } from '../plateforme/contrat/MontageVu.ts';
import type { Partie } from '../plateforme/contrat/Partie.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';
import type { SonVu } from '../plateforme/contrat/SonVu.ts';
import { HERTZ } from '../son/contexte.ts';
import { BORD_S, finDe, gainA, pistesEntendues, type PartieBornee } from '../son/mixage.ts';
import { GRILLE_S, LISSAGE_S } from '../son/monterMelange.ts';
import { gainDeBaisse, partDeBaisse } from './baisse.ts';
import { bords, dureeDe, dureeMesuree, finDuPlan, instantDe, mediaDe } from './temps.ts';
import { ouvrirWav, VOIES, type Wav } from './wav.ts';

/** Une partie monte et descend en 10 ms à ses bouts : deux moitiés d'un même son n'en font qu'une, sinon la coupe s'entend. */
const seSuivent = (avant: Plan, apres: Plan, demiImageS: number): boolean =>
	// À la vitesse 1, garder la hauteur ne change rien.
	avant.media === apres.media && avant.vitesse === apres.vitesse && (avant.vitesse === 1 || avant.garder_hauteur === apres.garder_hauteur)
	&& Math.abs(finDuPlan(avant) - apres.debut_s) <= demiImageS
	&& typeof avant.volume === 'number' && avant.volume === apres.volume && avant.fondu_fin_s === 0 && apres.fondu_debut_s === 0;

/** La même règle que `crates/commandes/src/montages/sons.rs`, essayée sur les mêmes valeurs. `morceau` est le média, `debut_s` la place dans la vidéo. */
export function sonsDesPlans(montage: Montage): Partie[] {
	const { plans, plans_muets, format: { images_par_s: ips } } = montage;
	const [sons, suite] = [[] as Partie[], bords(plans, ips)];
	let precedent: Plan | null = null;
	for (const [rang, plan] of plans.entries()) {
		const media = mediaDe(montage, plan.media);
		if (plans_muets || plan.muet || media?.genre !== 'video' || media.mesures.codec_son === null) { precedent = null; continue; }
		const { id, media: morceau, debut_s: depart_s, duree_s, vitesse, garder_hauteur, volume, fondu_debut_s, fondu_fin_s } = plan;
		const dernier = sons.at(-1);
		if (dernier !== undefined && precedent !== null && seSuivent(precedent, plan, 0.5 / ips)) sons[sons.length - 1] = { ...dernier, duree_s: dernier.duree_s! + duree_s, fondu_fin_s };
		else sons.push({ id, morceau, debut_s: instantDe(suite[rang], ips), depart_s, duree_s, vitesse, garder_hauteur, volume, fondu_debut_s, fondu_fin_s });
		precedent = plan;
	}
	return sons;
}

/** `origine` : où elle commence dans le son lu, en trames. `allure` : combien de trames elle y avance par trame jouée. */
type Sonore = PartieBornee & { adresse: string; origine: number; allure: number; baisse: number };

/** Celui qui est déjà à la vitesse de la partie, sinon celui d'origine : pas encore étiré, il se joue plus vite ou plus lentement. */
export function sonPret(sons: SonVu[], { morceau, vitesse, garder_hauteur }: Partie): { son: SonVu | undefined; etire: boolean } {
	const siens = sons.filter(({ media }) => media === morceau);
	const etire = siens.find((son) => son.vitesse === vitesse && (vitesse === 1 || son.garder_hauteur === garder_hauteur));
	return { son: etire ?? siens.find((son) => son.vitesse === 1), etire: etire !== undefined };
}

/** Chaque piste à part : deux sons ne se croisent que sur la même. Celui dont rien n'est prêt se tait. */
function sonores(vu: MontageVu): Sonore[][] {
	const { montage, sons } = vu;
	const mesuree = dureeMesuree(montage);
	const dureeS = dureeDe(montage, mesuree);
	return [sonsDesPlans(montage), ...pistesEntendues(montage.pistes).map(({ parties }) => parties)].map((parties) => parties.map((partie): Sonore => {
		const { morceau, vitesse, depart_s } = partie;
		// Joué plus vite faute d'être étiré, il change de hauteur ; sa place est déjà la bonne.
		const { son, etire } = sonPret(sons, partie);
		return {
			...partie, fin_s: finDe(partie, mesuree(morceau), dureeS), baisse: partie.baisse_db ?? 0,
			adresse: son?.adresse ?? '',
			origine: Math.round((depart_s / (etire ? vitesse : 1)) * HERTZ), allure: etire ? 1 : vitesse,
		};
	}));
}

const AVANCE_S = 4;
/** Le temps de poser ce qu'on vient de lire avant que la sortie y arrive. */
const DEPART_S = 0.1;
const MARGE_S = 0.02;
const VEILLE_MS = 200;

export type SonEnLecture = {
	/** L'instant du montage qu'on entend. Il ne bouge pas tant que le premier son n'est pas lu. */
	instant: () => number;
	/** Le montage ou ses sons ont changé : le nouveau mélange prend la suite de l'ancien, sans trou. */
	regler: (vu: MontageVu) => void;
	muter: (muet: boolean) => void;
	arreter: () => void;
};
type Reglages = { depuis: number; rythme: number; muet: boolean; adresse: (media: string) => string; echec: (cause: unknown) => void };
/** Ce qu'on a lu d'un son pour une seconde. `debut` et `bout` : les trames où il se joue ; `place` : où il en est dans son WAV ; `premiere` : où commencent `voies`. */
type Lu = { son: Sonore; parties: Sonore[]; rang: number; debut: number; bout: number; pas: number; place: (trame: number) => number; premiere: number; voies: Int16Array };
type Melange = { arret: AbortController; gain: GainNode; noeuds: Set<AudioBufferSourceNode> };

/** Tout se compte en trames depuis le départ : une seconde posée « à la suite » de l'autre laisserait une couture. */
export function jouerMontage(contexte: BaseAudioContext, depart: MontageVu, { depuis, rythme, muet, adresse, echec }: Reglages): SonEnLecture {
	let zero: number | null = null;
	let [prepare, joue]: [AbortController | null, Melange | null] = [null, null];
	const sortie = contexte.createGain();
	sortie.gain.value = muet ? 0 : 1;
	sortie.connect(contexte.destination);
	const ici = () => (zero === null ? 0 : contexte.currentTime * HERTZ - zero);
	const quand = (trame: number) => (zero! + trame) / HERTZ;
	const instantA = (trame: number) => depuis + (trame / HERTZ) * rythme;
	const trameA = (t: number) => Math.round(((t - depuis) / rythme) * HERTZ);

	function couper({ arret, gain, noeuds }: Melange, t: number): void {
		arret.abort();
		gain.gain.cancelScheduledValues(t);
		gain.gain.setValueAtTime(1, t);
		gain.gain.linearRampToValueAtTime(0, t + LISSAGE_S);
		for (const noeud of noeuds) noeud.stop(t + LISSAGE_S);
		if (noeuds.size === 0) gain.disconnect();
	}
	/** Le premier mélange lance l'horloge ; les suivants montent pendant que celui d'avant descend. */
	function monter(arret: AbortController): Melange {
		zero ??= Math.ceil((contexte.currentTime + DEPART_S) * HERTZ);
		const t = Math.max(quand(0), contexte.currentTime + MARGE_S);
		const gain = contexte.createGain();
		gain.connect(sortie);
		gain.gain.setValueAtTime(0, t);
		gain.gain.linearRampToValueAtTime(1, t + LISSAGE_S);
		if (joue !== null) couper(joue, t);
		[prepare, joue] = [null, { arret, gain, noeuds: new Set() }];
		return joue;
	}
	async function remplir(vu: MontageVu, arret: AbortController): Promise<void> {
		const pistes = sonores(vu);
		const fin = trameA(dureeDe(vu.montage, dureeMesuree(vu.montage)) + BORD_S);
		const wavs = new Map<string, Promise<Wav>>();
		const wavDe = (une: string) => { const wav = wavs.get(une) ?? ouvrirWav(adresse(une), arret.signal); wavs.set(une, wav); return wav; };
		let melange: Melange | null = null;
		let de = Math.max(0, Math.floor(ici()));
		do {
			const a = (Math.floor(de / HERTZ) + 1) * HERTZ;
			const lus = await Promise.all(pistes.flatMap((parties) => parties.map(async (son, rang): Promise<Lu | null> => {
				const [debut, bout] = [trameA(son.debut_s), Math.min(a, trameA(son.fin_s + BORD_S))];
				if (son.adresse === '' || son.fin_s <= son.debut_s || bout <= Math.max(de, debut)) return null;
				const pas = son.allure * rythme;
				const place = (trame: number) => son.origine + (trame - debut) * pas;
				const premiere = Math.floor(place(Math.max(de, debut)));
				// Entre deux trames, la sortie a besoin de celle d'après.
				const voies = await (await wavDe(son.adresse)).lire(premiere, Math.ceil(place(bout)) - premiere + (pas === 1 ? 0 : 1), arret.signal);
				return { son, parties, rang, debut, bout, pas, place, premiere, voies };
			})));
			if (arret.signal.aborted) return;
			melange ??= monter(arret);
			// Lu trop tard, son début ne se joue pas : posé au complet, tout le reste glisserait.
			const tot = Math.max(de, Math.ceil(ici() + MARGE_S * HERTZ));
			for (const lu of lus) if (lu !== null && tot < lu.bout) poser(lu, tot, a, vu.voix, melange);
			de = a;
			while (de < fin && de - ici() > AVANCE_S * HERTZ) {
				await new Promise((suite) => setTimeout(suite, VEILLE_MS));
				if (arret.signal.aborted) return;
			}
		} while (de < fin);
	}
	/** `tot` et `a` : le bout de cette seconde qui reste à jouer. */
	function poser({ son, parties, rang, debut, bout, pas, place, premiere, voies }: Lu, tot: number, a: number, voix: MontageVu['voix'], { arret, gain, noeuds }: Melange): void {
		const de = Math.max(tot, debut);
		const [saut, trames] = [Math.floor(place(de)) - premiere, voies.length / VOIES];
		if (trames <= saut) return;
		const tampon = contexte.createBuffer(VOIES, trames - saut, HERTZ);
		for (let voie = 0; voie < VOIES; voie++) {
			const canal = tampon.getChannelData(voie);
			for (let i = 0; i < canal.length; i++) canal[i] = voies[(saut + i) * VOIES + voie] / 32_768;
		}
		// La même grille pour tous les sons de cette seconde : là où deux se relaient, leurs gains font toujours 1.
		const points = Math.ceil((a - tot) / (GRILLE_S * HERTZ));
		const courbe = Float32Array.from({ length: points + 1 }, (_, i) => {
			const t = instantA(tot + ((a - tot) * i) / points);
			return gainA(parties, rang, t) * gainDeBaisse(son.baisse, son.baisse > 0 ? partDeBaisse(voix, t) : 0);
		});
		const volume = contexte.createGain();
		volume.gain.value = courbe[0];
		volume.gain.setValueCurveAtTime(courbe, quand(tot), (a - tot) / HERTZ);
		volume.connect(gain);
		const noeud = contexte.createBufferSource();
		noeud.buffer = tampon;
		noeud.playbackRate.value = pas;
		noeud.connect(volume);
		noeud.onended = () => { noeuds.delete(noeud); noeud.disconnect(); volume.disconnect(); if (arret.signal.aborted && noeuds.size === 0) gain.disconnect(); };
		noeud.start(quand(de), pas === 1 ? 0 : (place(de) % 1) / HERTZ);
		if (pas !== 1) noeud.stop(quand(bout));
		noeuds.add(noeud);
	}
	const regler = (vu: MontageVu) => {
		prepare?.abort();
		const arret = new AbortController();
		prepare = arret;
		remplir(vu, arret).catch((cause: unknown) => { if (!arret.signal.aborted) echec(cause); });
	};
	regler(depart);
	return {
		instant: () => instantA(Math.max(0, ici())),
		regler,
		muter: (oui) => { sortie.gain.setTargetAtTime(oui ? 0 : 1, contexte.currentTime, LISSAGE_S / 3); },
		arreter: () => {
			prepare?.abort();
			if (joue !== null) couper(joue, contexte.currentTime);
			setTimeout(() => sortie.disconnect(), (MARGE_S + LISSAGE_S) * 4000);
		},
	};
}
