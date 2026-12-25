// Une seule sortie de son pour toute la page : les navigateurs en limitent le nombre, et chacune garde de la mémoire.
let contexte: AudioContext | null = null;

export function sortieDuSon(): AudioContext {
	if (contexte === null) {
		contexte = new AudioContext({ latencyHint: 'interactive' });
		// Un téléphone endort la sortie (appel, écran éteint) : le geste suivant la réveille.
		const reveiller = () => { if (contexte?.state !== 'running') contexte?.resume().catch((cause: unknown) => console.warn('Son endormi', cause)); };
		addEventListener('pointerdown', reveiller, { capture: true, passive: true });
		addEventListener('keydown', reveiller, { capture: true });
	}
	if (contexte.state !== 'running') contexte.resume().catch((cause: unknown) => console.warn('Son endormi', cause));
	return contexte;
}
