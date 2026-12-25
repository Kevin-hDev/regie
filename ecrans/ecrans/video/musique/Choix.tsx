// La musique que Régie ne pose pas : ajoutée dans l'appli du réseau, déjà dans la vidéo, ou aucune. Celle qu'elle pose se choisit dans la liste, en dessous.
import { Ban, Check, Film, Smartphone, type LucideIcon } from 'lucide-react';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/musique.ts';
import type { MusiqueVideo } from './useMusique.ts';

const CHOIX: { choix: keyof typeof T.CHOIX; icone: LucideIcon }[] = [{ choix: 'dans_le_reseau', icone: Smartphone }, { choix: 'deja_dedans', icone: Film }, { choix: 'sans', icone: Ban }];

export function Choix({ musique: { choix: actuel, choisirMusique } }: { musique: MusiqueVideo }) {
	return (
		<ul className="choix-musique" aria-label={T.CHOIX_TITRE}>
			{CHOIX.map(({ choix, icone: Icone }) => (
				<li key={choix}>
					<button type="button" className="ligne-musique" aria-pressed={actuel === choix} onClick={() => choisirMusique(choix)}>
						<Icone className="icone" aria-hidden /><span className="nom">{fr(T.CHOIX[choix])}</span>{actuel === choix && <Check className="icone" aria-hidden />}
					</button>
				</li>
			))}
		</ul>
	);
}
