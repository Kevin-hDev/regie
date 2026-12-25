// Les fichiers montrés à la boîte à outils : un refusé garde sa ligne, avec la phrase de Régie, et ne part pas.
import { File, Film, Image, Music, X, type LucideIcon } from 'lucide-react';
import { flushSync } from 'react-dom';
import { Affiche } from '../../composants/Affiche.tsx';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import type { Examen } from '../../donnees/useExamens.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Cible } from '../../plateforme/contrat/Cible.ts';
import type { Genre } from '../../plateforme/contrat/Genre.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/outils.ts';
import { cleCible, retirerDesOutils } from './liste.ts';

const ICONES: Record<Genre, LucideIcon> = { video: Film, son: Music, image: Image, texte: File, autre: File };

/** En attendant que Régie le lise : la fin de son emplacement. */
const nomProvisoire = (cible: Cible): string => ('lieu' in cible ? cible.lieu : 'chemin' in cible ? cible.chemin : '').split(/[\\/]/).at(-1) ?? '';

export function Fichiers({ examens, apresRetrait }: { examens: Examen[]; apresRetrait: () => void }) {
	const plateforme = usePlateforme();
	const retirer = (bouton: HTMLButtonElement, cle: string) => {
		const liste = bouton.closest('ul')!;
		const rang = [...liste.children].indexOf(bouton.closest('li')!);
		flushSync(() => retirerDesOutils(cle));
		// Le focus passe à la ligne suivante, ou à la précédente ; sans ligne, au choix de fichiers.
		const suivante = liste.children[Math.min(rang, liste.children.length - 1)];
		if (liste.isConnected && suivante) suivante.querySelector<HTMLButtonElement>('button[aria-label]')?.focus();
		else apresRetrait();
	};
	return (
		<ul className="fichiers-outils defile" aria-label={T.LISTE}>
			{examens.map(({ cible, fichier, erreur, reessayer }) => {
				const cle = cleCible(cible);
				const nom = fichier?.nom ?? nomProvisoire(cible);
				return (
					<li key={cle}>
						<Affiche petite adresse={fichier?.affiche ? plateforme.media(fichier.affiche) : null} icone={ICONES[fichier?.genre ?? 'autre']} />
						<div>
							<p className="coupe">{nom}</p>
							{fichier && <p className="discret petit">{T.resume(fichier.genre, fichier.largeur, fichier.hauteur, fichier.duree_s, fichier.octets)}</p>}
							{!fichier && !erreur && <p className="discret petit" role="status">{T.EXAMEN}</p>}
							{erreur && <p className="souci petit" role="alert">{fr(erreur.message)}</p>}
							{erreur?.reessayable && <Bouton genre="lien" onClick={reessayer}>{T.REESSAYER}</Bouton>}
						</div>
						<BoutonIcone icone={X} nom={T.retirer(nom)} onClick={(evenement) => retirer(evenement.currentTarget, cle)} />
					</li>
				);
			})}
		</ul>
	);
}
