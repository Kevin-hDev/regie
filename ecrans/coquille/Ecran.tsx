import { ChevronLeft } from 'lucide-react';
import { createContext, use, type ReactNode } from 'react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Infobulle } from '../composants/Infobulle.tsx';
import { fr } from '../textes/francais.ts';

export const CoquilleContexte = createContext<{ ouverte: boolean; basculer: () => void } | null>(null);

type Props = { titre: string; sousTitre?: string; retour?: () => void; outils?: ReactNode; className?: string; children: ReactNode };

/** Un écran : sa barre d'outils, puis son contenu. */
export function Ecran({ titre, sousTitre, retour, outils, className = 'defile', children }: Props) {
	const barre = use(CoquilleContexte);
	return (
		<>
			<header className="outils" data-tauri-drag-region="deep">
				{retour && barre === null && <BoutonIcone icone={ChevronLeft} nom="Retour" onClick={retour} />}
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
