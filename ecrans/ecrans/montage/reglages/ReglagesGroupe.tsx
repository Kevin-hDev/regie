// Plusieurs éléments choisis : pas de réglage, les gestes qui valent pour tous.
import { ClipboardCopy, Copy, Scissors, SquareScissors, Trash2, type LucideIcon } from 'lucide-react';
import { Bouton } from '../../../composants/Bouton.tsx';
import type { LecteurMontage } from '../../../montage/useLecteurMontage.ts';
import { COPIER } from '../../../textes/composants.ts';
import { COUPER, DUPLIQUER, SUPPRIMER } from '../../../textes/musique.ts';
import { EMPORTER } from '../../../textes/pistesMontage.ts';
import { useGestesMontage } from '../pistes/useGestesMontage.ts';
import type { EtatMontage } from '../useMontage.ts';

export function ReglagesGroupe({ montage, lecteur, fige }: { montage: EtatMontage; lecteur: LecteurMontage; fige: boolean }) {
	// Seul un pas au clavier amène ailleurs dans les pistes, et il n'y en a pas ici.
	const gestes = useGestesMontage(montage, lecteur, () => {});
	const bouton = (icone: LucideIcon, nom: string, faire: () => void, disabled = fige) => <Bouton icone={icone} disabled={disabled} onClick={faire}>{nom}</Bouton>;
	return (
		<div className="boutons-ligne">
			{bouton(Scissors, COUPER, gestes.couper)}
			{bouton(Copy, DUPLIQUER, () => gestes.dupliquer())}
			{bouton(ClipboardCopy, COPIER, gestes.copier, false)}
			{bouton(SquareScissors, EMPORTER, gestes.emporter)}
			{bouton(Trash2, SUPPRIMER, () => gestes.supprimer())}
		</div>
	);
}
