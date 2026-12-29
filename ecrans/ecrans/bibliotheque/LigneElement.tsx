import { Image, Mic, Music, TriangleAlert, Volume2, type LucideIcon } from 'lucide-react';
import { Affiche } from '../../composants/Affiche.tsx';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { virgules } from '../../langue/ponctuation.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Alerte } from '../../plateforme/contrat/Alerte.ts';
import type { ElementVu } from '../../plateforme/contrat/ElementVu.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import { autresAlertes, nombreVideos } from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { horloge } from '../../textes/temps.ts';
import { motsDe, parGravite } from './alertes.ts';

export const ICONES: Record<Rayon, LucideIcon> = { musique: Music, bruitage: Volume2, voix: Mic, image: Image };

/** La plus grave, et combien d'autres : l'infobulle les nomme toutes. */
function Risque({ alertes }: { alertes: Alerte[] }) {
	const noms = parGravite(alertes).map((alerte) => motsDe(alerte).nom);
	return (
		<Infobulle texte={virgules(noms)}>
			<span className="risque discret"><TriangleAlert className="icone petite" aria-hidden /><span className="coupe">{fr(noms[0])}</span>{noms.length > 1 && <span>{autresAlertes(noms.length - 1)}</span>}</span>
		</Infobulle>
	);
}

export function LigneElement({ element: { rayon, titre, auteur, alertes, videos, mesures } }: { element: ElementVu }) {
	const Icone = ICONES[rayon];
	return (
		<div className="ligne-element">
			<Icone className="icone" aria-hidden />
			<div className="nom">
				<Infobulle texte={titre} siCoupe><b className="coupe">{fr(titre)}</b></Infobulle>
				<span className="discret coupe">{fr(auteur)}</span>
			</div>
			{alertes.length > 0 && <Risque alertes={alertes} />}
			<span className="servi discret fin">{videos > 0 && nombreVideos(videos)}</span>
			<span className="duree discret fin">{mesures && horloge(mesures.duree_s)}</span>
		</div>
	);
}

export function CarteElement({ element: { titre, vignette, alertes, videos } }: { element: ElementVu }) {
	const plateforme = usePlateforme();
	return (
		<div className="carte-element">
			<Affiche adresse={vignette === null ? null : plateforme.media(vignette)} icone={Image} />
			<Infobulle texte={titre} siCoupe><b className="coupe">{fr(titre)}</b></Infobulle>
			{alertes.length > 0 ? <Risque alertes={alertes} /> : <span className="discret coupe">{videos > 0 && nombreVideos(videos)}</span>}
		</div>
	);
}
