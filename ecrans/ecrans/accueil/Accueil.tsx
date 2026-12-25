// Ce qui attend un geste, puis les vidéos à finir, puis les dernières modifiées.
import { Sprout } from 'lucide-react';
import { useSyncExternalStore } from 'react';
import { Groupe } from '../../composants/Groupe.tsx';
import { Bandeau, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { lien, lienVideo } from '../../coquille/route.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { RECENTES, TOUT_VOIR, aujourdhui } from '../../textes/accueil.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { fr } from '../../textes/francais.ts';
import { DANS_L_EXEMPLE } from '../../textes/lancement.ts';
import { VIDE } from '../../textes/videos.ts';
import { QuitterExemple } from '../lancement/QuitterExemple.tsx';
import { LigneVideo } from '../videos/LigneVideo.tsx';
import { ARegarder } from './ARegarder.tsx';
import { Bande } from './Bande.tsx';
import { aFinir, recentes, resumeManques } from './choix.ts';
import { SansVideo } from './SansVideo.tsx';
import '../videos/videos.css';
import './accueil.css';

const CARTES_MAX = 20;
const LIGNES = 6;

// L'appli peut rester ouverte plusieurs jours : la date se relit quand on revient à la fenêtre.
const auRetour = (relire: () => void) => {
	addEventListener('focus', relire);
	return () => removeEventListener('focus', relire);
};

export function Accueil() {
	const date = useSyncExternalStore(auRetour, aujourdhui);
	const demarrage = useLecture({ type: 'demarrage' }).donnees;
	const { donnees: videos = [], etat, reessayer } = useLecture({ type: 'videos' });
	// Elle ne retient pas la page : sa ligne, rare, vient en dernier.
	const { donnees: elements = [] } = useLecture({ type: 'bibliotheque' });
	const listes = demarrage?.atelier?.fiche.listes ?? [];
	const finir = aFinir(videos, listes);
	const dernieres = recentes(videos).slice(0, LIGNES);
	return (
		<Ecran titre={TITRES.accueil} sousTitre={date} outils={<RechercheGlobale />}>
			{demarrage?.atelier?.exemple && <Bandeau icone={Sprout} texte={DANS_L_EXEMPLE} action={<QuitterExemple />} />}
			<div className="accueil">
				{/* Un dossier absent se dit même quand les vidéos ne se lisent pas, mais jamais avant elles : la page sauterait. */}
				{demarrage && (etat.confirme || etat.erreur) && <ARegarder demarrage={demarrage} videos={videos} elements={elements} />}
				<Zone etat={etat} vide={videos.length === 0} reessayer={reessayer} siVide={<SansVideo />}>
					<Groupe nom={TITRES.finir} memoire="accueil-finir" resume={resumeManques(finir)} action={finir.length > 0 && <a className="tout-voir" href={lien('videos/finir')}>{TOUT_VOIR}</a>}>
						{finir.length > 0 ? <Bande nom={TITRES.finir} videos={finir.slice(0, CARTES_MAX)} listes={listes} /> : <p className="discret">{fr(VIDE.finir)}</p>}
					</Groupe>
					{dernieres.length > 0 && (
						<Groupe nom={RECENTES} memoire="accueil-recentes">
							<ul className="dernieres" aria-label={RECENTES}>
								{dernieres.map((video) => <li key={video.id}><a href={lienVideo(video.id)}><LigneVideo video={video} listes={listes} /></a></li>)}
							</ul>
						</Groupe>
					)}
				</Zone>
			</div>
		</Ecran>
	);
}
