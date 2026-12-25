// Écouter un morceau seul : lecture, place dans le morceau.
import { Pause, Play } from 'lucide-react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Curseur } from '../composants/Curseur.tsx';
import { horloge } from '../textes/temps.ts';
import { useEcoute } from './useEcoute.ts';

export function Ecoute({ adresse, dureeS, titre }: { adresse: string; dureeS: number; titre: string }) {
	const { son, etat, relire, jouer, arreter, branchements } = useEcoute();
	return (
		<div className="ecoute">
			<audio {...branchements} src={adresse} />
			<BoutonIcone icone={etat.lecture ? Pause : Play} nom={etat.lecture ? 'Pause' : `Écouter ${titre}`} onClick={() => (etat.lecture ? arreter() : jouer())} />
			{etat.panne ? <p className="discret">Ce morceau ne se lit pas ici.</p> : <Curseur nom="Place" valeur={etat.instant} min={0} max={dureeS} pas={1} texte={`${horloge(etat.instant)} / ${horloge(dureeS)}`} quand={(instant) => { if (son.current) son.current.currentTime = instant; relire(); }} />}
		</div>
	);
}
