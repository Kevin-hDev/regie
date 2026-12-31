// Le micro, derrière une porte à nous : l'ouvrir, lire son niveau, enregistrer, le fermer. Rien d'autre ne touche à lui.
import { sortieDuSon } from '../son/contexte.ts';

export type Micro = { id: string; nom: string };
export type Panne = 'refuse' | 'aucun' | 'erreur';
export class MicroEnPanne extends Error {
	readonly panne: Panne;
	constructor(panne: Panne, cause?: unknown) {
		super(panne, { cause });
		this.panne = panne;
	}
}

export type Ecoute = {
	micros: Micro[]; choisi: string;
	/** De 0 à 1, à l'instant. */ niveau: () => number;
	/** `plein` : la prise a atteint sa limite ; `coupe` : le micro s'est arrêté seul, débranché. Il faut l'arrêter. Échoue si le micro n'est déjà plus là. */ commencer: (plein: () => void, coupe: () => void) => void;
	/** Rend ce que le micro a donné, même quand il s'est arrêté avant. */ arreter: () => Promise<Uint8Array<ArrayBuffer>>;
	/** Coupe le micro. Sans danger à répéter. */ fermer: () => void;
};

const PANNES: Record<string, Panne> = { NotAllowedError: 'refuse', SecurityError: 'refuse', NotFoundError: 'aucun', OverconstrainedError: 'aucun' };

export async function ouvrirMicro(limites: { octets: number; secondes: number }, id?: string): Promise<Ecoute> {
	if (navigator.mediaDevices?.getUserMedia === undefined || typeof MediaRecorder === 'undefined') throw new MicroEnPanne('aucun');
	let flux: MediaStream;
	try {
		flux = await navigator.mediaDevices.getUserMedia({ audio: id === undefined ? true : { deviceId: { exact: id } } });
	} catch (cause) {
		throw new MicroEnPanne(PANNES[(cause as Error).name] ?? 'erreur', cause);
	}
	const fermerPistes = () => flux.getTracks().forEach((piste) => piste.stop());
	try {
		const appareils = await navigator.mediaDevices.enumerateDevices();
		const micros = appareils.filter(({ kind }) => kind === 'audioinput').slice(0, 20).map(({ deviceId, label }) => ({ id: deviceId, nom: label }));
		const contexte = sortieDuSon();
		const source = contexte.createMediaStreamSource(flux);
		const mesure = contexte.createAnalyser();
		source.connect(mesure);
		const points = new Float32Array(mesure.fftSize);
		let enregistreur: MediaRecorder | null = null;
		let minuteur: ReturnType<typeof setTimeout> | undefined;
		let morceaux: Blob[] = [];
		let pese = 0;
		let panne: unknown = null;
		return {
			micros, choisi: flux.getAudioTracks()[0]?.getSettings().deviceId ?? '',
			niveau: () => { mesure.getFloatTimeDomainData(points); return Math.min(1, Math.sqrt(points.reduce((somme, point) => somme + point * point, 0) / points.length) * 4); },
			commencer: (plein, coupe) => {
				// Débranché pendant le compte à rebours : l'enregistreur se dirait en marche, sans rien prendre.
				if (!flux.active) throw new MicroEnPanne('aucun');
				morceaux = [];
				pese = 0;
				enregistreur = new MediaRecorder(flux);
				enregistreur.ondataavailable = ({ data }) => {
					pese += data.size;
					if (pese <= limites.octets) morceaux.push(data);
					else plein();
				};
				// Un micro débranché, ou une erreur : le dernier morceau arrive, puis `stop`.
				enregistreur.onerror = (evenement) => { panne = evenement; };
				enregistreur.onstop = coupe;
				enregistreur.start(1000);
				minuteur = setTimeout(plein, limites.secondes * 1000);
			},
			arreter: () => new Promise((rendre, rejeter) => {
				clearTimeout(minuteur);
				const finir = () => {
					if (pese === 0) return rejeter(new MicroEnPanne('erreur', panne));
					new Blob(morceaux).arrayBuffer().then((octets) => rendre(new Uint8Array(octets)), rejeter);
				};
				if (enregistreur === null || enregistreur.state === 'inactive') return finir();
				enregistreur.onstop = finir;
				enregistreur.stop();
			}),
			fermer: () => {
				clearTimeout(minuteur);
				if (enregistreur !== null && enregistreur.state !== 'inactive') { enregistreur.onstop = null; enregistreur.stop(); }
				source.disconnect();
				fermerPistes();
			},
		};
	} catch (cause) {
		fermerPistes();
		throw new MicroEnPanne('erreur', cause);
	}
}
