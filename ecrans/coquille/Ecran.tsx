import { CircleQuestionMark } from 'lucide-react';
import { type ReactNode, useId, useRef } from 'react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Infobulle } from '../composants/Infobulle.tsx';
import { EXPLIQUER } from '../textes/explications.ts';
import { fr } from '../textes/francais.ts';
import { Explication } from './Explication.tsx';
import { useExplication } from './explique.ts';
import { useRoute } from './route.ts';

type Props = { titre: string; entete?: ReactNode; sousTitre?: string; outils?: ReactNode; className?: string; children?: ReactNode };

/** Un écran : sa barre d'outils, ce qui l'explique, puis son contenu. `entete` remplace le titre affiché, quand il ne fait pas que se lire. */
export function Ecran({ titre, entete, sousTitre, outils, className = 'defile', children }: Props) {
	const page = useRoute().chemin;
	const { explication, ouverte, ouvrir } = useExplication(page);
	const bande = useId();
	const aide = useRef<HTMLButtonElement>(null);
	return (
		<>
			<header className="outils" data-tauri-drag-region="deep">
				<div className="titre">
					{entete ?? <Infobulle texte={titre} siCoupe><h1 className="coupe">{fr(titre)}</h1></Infobulle>}
					{sousTitre && <p className="coupe">{fr(sousTitre)}</p>}
				</div>
				{outils}
				{explication && <BoutonIcone ref={aide} className="aide" icone={CircleQuestionMark} nom={EXPLIQUER} aria-expanded={ouverte} aria-controls={ouverte ? bande : undefined} onClick={() => ouvrir(!ouverte)} />}
			</header>
			{explication && ouverte && <Explication id={bande} page={page} textes={explication} quandFermer={() => { ouvrir(false); aide.current?.focus(); }} />}
			<main className={className} tabIndex={-1} aria-label={fr(titre)}>{children}</main>
		</>
	);
}
