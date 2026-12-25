import type { ReactNode } from 'react';
import { Infobulle } from '../composants/Infobulle.tsx';
import { fr } from '../textes/francais.ts';

type Props = { titre: string; entete?: ReactNode; sousTitre?: string; outils?: ReactNode; className?: string; children?: ReactNode };

/** Un écran : sa barre d'outils, puis son contenu. `entete` remplace le titre affiché, quand il ne fait pas que se lire. */
export function Ecran({ titre, entete, sousTitre, outils, className = 'defile', children }: Props) {
	return (
		<>
			<header className="outils" data-tauri-drag-region="deep">
				<div className="titre">
					{entete ?? <Infobulle texte={titre} siCoupe><h1 className="coupe">{fr(titre)}</h1></Infobulle>}
					{sousTitre && <p className="coupe">{fr(sousTitre)}</p>}
				</div>
				{outils}
			</header>
			<main className={className} tabIndex={-1} aria-label={fr(titre)}>{children}</main>
		</>
	);
}
