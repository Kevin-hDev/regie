// Une autre langue se lit avec la page entière. La recharger jetterait ce qui n'est écrit qu'à l'écran : on attend que ce soit envoyé ou effacé.
import { enAttente } from '../donnees/envois.ts';

const RELU_MS = 1_000;
const touches = new WeakSet<EventTarget>();
let attente: ReturnType<typeof setInterval> | null = null;

export const suivreSaisies = (): void => addEventListener('input', ({ target }) => { if (target) touches.add(target); }, true);

const ecritEnCours = (): boolean => [...document.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>('textarea, input:not([type=range])')].some((champ) => touches.has(champ) && champ.value !== '');

export function recharger(): void {
	const essayer = () => { if (!ecritEnCours() && !enAttente()) location.reload(); };
	attente ??= setInterval(essayer, RELU_MS);
	essayer();
}
