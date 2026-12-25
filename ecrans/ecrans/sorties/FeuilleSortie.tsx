// La feuille d'une sortie : la vidéo dont on parle, ce qui se règle, et un envoi qui garde tout s'il est refusé.
import type { ReactNode } from 'react';
import { Affiche } from '../../composants/Affiche.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { RENONCER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import { useAffiche } from '../videos/LigneVideo.tsx';
import './sorties.css';

type Props = {
	titre: string; video: VideoVue; /** À côté de la vidéo. */ autre?: ReactNode; children: ReactNode;
	bouton: string; /** Un autre geste, avant « Renoncer ». */ geste?: ReactNode; enCours: boolean; envoyer: () => void; quandFerme: () => void;
};

export function FeuilleSortie({ titre, video, autre, children, bouton, geste, enCours, envoyer, quandFerme }: Props) {
	const affiche = useAffiche();
	// Fermée pendant l'envoi, un refus se dirait sans rien à corriger.
	const renoncer = () => { if (!enCours) quandFerme(); };
	return (
		<Feuille titre={titre} quandFerme={renoncer} actions={<>{geste}<Bouton onClick={renoncer}>{RENONCER}</Bouton><Bouton genre="fort" enCours={enCours} onClick={envoyer}>{bouton}</Bouton></>}>
			<div className="feuille-sortie" onKeyDown={({ key, target }) => { if (key === 'Enter' && target instanceof HTMLInputElement && !enCours) envoyer(); }}>
				<div className="video-visee"><Affiche adresse={affiche(video)} petite /><div><b>{fr(video.titre)}</b></div>{autre}</div>
				{children}
			</div>
		</Feuille>
	);
}
