// Une seule sortie de son pour toute la page : les navigateurs en limitent le nombre, et chacune garde de la mémoire.
let contexte: AudioContext | null = null;
/** Celle des sons que prépare le moteur pour un montage : lus seconde par seconde puis convertis, ils auraient une couture à chaque fois. */
export const HERTZ = 48_000;

export function sortieDuSon(): AudioContext {
	if (contexte === null) {
		contexte = new AudioContext({ latencyHint: 'interactive', sampleRate: HERTZ });
		// Le système peut endormir la sortie (veille) : le geste suivant la réveille.
		const reveiller = () => { if (contexte?.state !== 'running') contexte?.resume().catch((cause: unknown) => console.warn('Son endormi', cause)); };
		addEventListener('pointerdown', reveiller, { capture: true, passive: true });
		addEventListener('keydown', reveiller, { capture: true });
	}
	if (contexte.state !== 'running') contexte.resume().catch((cause: unknown) => console.warn('Son endormi', cause));
	return contexte;
}
