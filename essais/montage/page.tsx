// La page d'essai du lecteur de montage, jamais dans l'appli : elle joue ce qu'on lui donne, et note ce qu'elle peint et ce qu'elle pose.
import { StrictMode, useState } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { useLecteurMontage, type LecteurMontage } from '../../ecrans/montage/useLecteurMontage.ts';
import type { MontageVu } from '../../ecrans/plateforme/contrat/MontageVu.ts';
import { HERTZ, sortieDuSon } from '../../ecrans/son/contexte.ts';

/** Un son posé, en trames de la sortie. */
type Pose = { trame: number; trames: number; allure: number; premier: number; dernier: number };
/** `son` : l'instant qu'on entend, calculé d'après la première pose et non d'après le lecteur. `peinte` : le rang lu sur la toile. */
type Releve = { son: number; peinte: number };
export type Essai = {
	lecteur: LecteurMontage; changer: (vu: MontageVu) => void; monter: (vu: MontageVu) => void; retirer: () => void;
	poses: Pose[]; enCours: () => number; /** Le plus fort de ce qui sort en ce moment, de 0 à 1. */ niveau: () => number; peinte: () => number; relever: () => Promise<Releve[]>;
};

// Sans cela, la toile se vide dès que l'écran l'a montrée : on ne pourrait plus la relire.
const { getContext } = HTMLCanvasElement.prototype;
HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement, sorte: string, reglages?: object) {
	return getContext.call(this, sorte as '2d', { ...reglages, preserveDrawingBuffer: true });
} as typeof getContext;

const poses: Pose[] = [];
const vivants = new Set<AudioScheduledSourceNode>();
const { start } = AudioBufferSourceNode.prototype;
AudioBufferSourceNode.prototype.start = function (quand = 0, de = 0) {
	const canal = this.buffer!.getChannelData(0);
	poses.push({ trame: quand * HERTZ, trames: canal.length, allure: this.playbackRate.value, premier: canal[0], dernier: canal.at(-1)! });
	vivants.add(this);
	this.addEventListener('ended', () => vivants.delete(this));
	start.call(this, quand, de);
};

let sonde: AnalyserNode | null = null;
const connect = AudioNode.prototype.connect as (this: AudioNode, vers: AudioNode) => AudioNode;
AudioNode.prototype.connect = function (this: AudioNode, vers: AudioNode) {
	if (vers instanceof AudioDestinationNode) { sonde ??= new AnalyserNode(vers.context); connect.call(this, sonde); }
	return connect.call(this, vers);
} as AudioNode['connect'];
function niveau(): number {
	const lus = new Float32Array(sonde?.fftSize ?? 0);
	sonde?.getFloatTimeDomainData(lus);
	return lus.reduce((haut, lu) => Math.max(haut, Math.abs(lu)), 0);
}

const petite = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
/** Le rang que porte l'image en huit bandes (`montageFichiers.ts`), relu au milieu de chacune. */
function peinte(): number {
	petite.drawImage(document.querySelector('canvas')!, 0, 0, 16, 1);
	const { data } = petite.getImageData(0, 0, 16, 1);
	return [0, 1, 2, 3, 4, 5, 6, 7].reduce((rang, bande) => rang + (data[(bande * 2 + 1) * 4] > 128 ? 2 ** bande : 0), 0);
}
const passage = () => new Promise(requestAnimationFrame);
/** De la prochaine lecture à sa fin, à chaque image peinte. */
async function relever(): Promise<Releve[]> {
	const releves: Releve[] = [];
	while (!essai.lecteur.lecture) await passage();
	const finir = essai.lecteur.suivre(() => { if (poses.length > 0) releves.push({ son: sortieDuSon().currentTime - poses[0].trame / HERTZ, peinte: peinte() }); });
	while (essai.lecteur.lecture) await passage();
	finir();
	return releves;
}

function Page({ depart }: { depart: MontageVu }) {
	const [vu, changer] = useState(depart);
	const lecteur = useLecteurMontage(vu, (media) => `/essai/${media}`);
	Object.assign(essai, { lecteur, changer });
	return (
		<>
			<canvas ref={lecteur.toile} style={{ height: '90vh' }} />
			<button type="button" onClick={lecteur.basculer}>{lecteur.lecture ? 'Pause' : 'Lire'}</button>
		</>
	);
}

let racine: Root | null = null;
const essai = {
	poses, peinte, relever, niveau, enCours: () => vivants.size,
	monter: (vu) => { racine = createRoot(document.getElementById('racine')!); racine.render(<StrictMode><Page depart={vu} /></StrictMode>); },
	retirer: () => racine?.unmount(),
} as Essai;
Object.assign(window, { essai });
