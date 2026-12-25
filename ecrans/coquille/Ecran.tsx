import type { ReactNode } from 'react';
import { Infobulle } from '../composants/Infobulle.tsx';
import { fr } from '../textes/francais.ts';

type Props = { titre: string; sousTitre?: string; outils?: ReactNode; className?: string; children?: ReactNode };

/** Un écran : sa barre d'outils, puis son contenu. */
export function Ecran({ titre, sousTitre, outils, className = 'defile', children }: Props) {
	return (
		<>
			<header className="outils" data-tauri-drag-region="deep">
				<div className="titre">
					<Infobulle texte={titre} siCoupe><h1 className="coupe">{fr(titre)}</h1></Infobulle>
					{sousTitre && <p className="coupe">{fr(sousTitre)}</p>}
				</div>
				{outils}
			</header>
			<main className={className} tabIndex={-1} aria-label={fr(titre)}>{children}</main>
		</>
	);
}
