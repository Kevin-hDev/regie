// Les sons trouvés dans le volet d'une vidéo : un clic fait entendre, sur place.
import { useEffect, useState, type ReactNode } from 'react';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { SonTrouve } from '../../../plateforme/contrat/SonTrouve.ts';
import { useEcoute } from '../../../son/useEcoute.ts';
import { SonsTrouves } from '../../bibliotheque/SonsTrouves.tsx';
import { cleSon, type Trouves } from '../../bibliotheque/useSonsTrouves.ts';

type Props = {
	trouves: Trouves; gestes: (son: SonTrouve) => ReactNode;
	/** La vidéo à côté : elle s'arrête quand un son part, et le son quand elle part. */ avantEcoute: () => void; silence: boolean;
	/** Au double-clic. */ quandPrendre: (son: SonTrouve) => void;
};

export function SonsDeLaVideo({ trouves, gestes, avantEcoute, silence, quandPrendre }: Props) {
	const plateforme = usePlateforme();
	const [ecoute, setEcoute] = useState<string | null>(null);
	const { etat, jouer, arreter, branchements } = useEcoute();
	useEffect(() => { if (silence) arreter(); }, [silence]);
	// Ajouté ou écarté par la recherche, le son qui joue n'a plus de bouton pour l'arrêter.
	const cache = !trouves.sons.some((son) => cleSon(son) === ecoute);
	useEffect(() => { if (cache) arreter(); }, [cache]);

	const joue = (son: SonTrouve) => ecoute === cleSon(son) && etat.lecture;
	const lancer = (son: SonTrouve) => {
		if (son.adresse === null) return;
		setEcoute(cleSon(son));
		avantEcoute();
		jouer(plateforme.media(son.adresse));
	};
	return (
		<>
			{/* Hors de la section, qui peut partir pendant l'écoute ; et sans l'instant, que rien n'affiche ici : il redessinerait la liste plusieurs fois par seconde. */}
			<audio {...branchements} onTimeUpdate={undefined} />
			{/* Recliquer pendant l'écoute ne fait rien : un double-clic ne doit ni la relancer ni la couper. */}
			<SonsTrouves trouves={trouves} gestes={gestes} choisi={ecoute} lecture={etat.lecture} panne={etat.panne}
				choisir={(son) => { if (!joue(son)) lancer(son); }} basculer={(son) => (joue(son) ? arreter() : lancer(son))}
				quandOuvrir={(son) => { arreter(); quandPrendre(son); }} />
		</>
	);
}
