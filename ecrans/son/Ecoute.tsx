// Écouter un son seul : lecture, place dans le son, et Espace.
import { Pause, Play } from 'lucide-react';
import { useEffect, useImperativeHandle, useRef, type RefObject } from 'react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Curseur } from '../composants/Curseur.tsx';
import { useEspace } from '../lecteur/useEspace.ts';
import { PLACE, SON_ILLISIBLE, ecouter } from '../textes/bibliotheque.ts';
import { fr } from '../textes/francais.ts';
import { horloge } from '../textes/temps.ts';
import { PAUSE } from '../textes/video.ts';
import { arreterAilleurs, useEcoute } from './useEcoute.ts';
import './morceau.css';

/** Pour qui commande l'écoute d'ailleurs, et dit sur ses propres boutons si elle joue. */
export type Liaison = { commande?: RefObject<(() => void) | null>; quandEtat?: (lecture: boolean, panne: boolean) => void };

/** dureeS null : pas encore mesurée, elle se lit dans le fichier. */
export function Ecoute({ adresse, dureeS, titre, commande, quandEtat }: { adresse: string; dureeS: number | null; titre: string } & Liaison) {
	const zone = useRef<HTMLDivElement>(null);
	const { son, etat, relire, jouer, arreter, branchements } = useEcoute();
	// L'élément lui-même : l'état affiché a un instant de retard, et un second appui rapide relancerait au lieu d'arrêter.
	const basculer = () => (son.current?.paused === false ? arreter() : jouer());
	useEspace(() => { if (!arreterAilleurs(son.current)) basculer(); }, zone);
	useImperativeHandle(commande, () => basculer);
	// Démonté, l'élément se tait sans plus rien dire : le ménage le dit à sa place.
	useEffect(() => { quandEtat?.(etat.lecture, etat.panne); return () => quandEtat?.(false, false); }, [etat.lecture, etat.panne]);
	const duree = dureeS ?? etat.duree;
	return (
		<div ref={zone} className="ecoute">
			<audio {...branchements} src={adresse} preload={dureeS === null ? 'metadata' : 'none'} />
			<BoutonIcone icone={etat.lecture ? Pause : Play} nom={etat.lecture ? PAUSE : ecouter(titre)} onClick={basculer} />
			{etat.panne ? <p className="discret" role="status">{fr(SON_ILLISIBLE)}</p> : <Curseur nom={PLACE} valeur={etat.instant} min={0} max={duree} pas={1} texte={`${horloge(etat.instant)} / ${horloge(duree)}`} quand={(instant) => { if (son.current) son.current.currentTime = instant; relire(); }} />}
		</div>
	);
}
