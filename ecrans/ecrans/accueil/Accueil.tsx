// Ce qui attend un geste, les vidéos à finir, les prêtes, ce qui sort bientôt, puis les dernières sorties et modifications.
import { Sprout } from 'lucide-react';
import { Groupe } from '../../composants/Groupe.tsx';
import { Bandeau, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { lien, lienVideo } from '../../coquille/route.ts';
import { useDossier, useVideos } from '../../donnees/dossierChoisi.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import type { ActionPassee } from '../../plateforme/contrat/ActionPassee.ts';
import { DERNIERES_SORTIES, RECENTES, SEPT_JOURS, TOUT_VOIR, aujourdhui, resumeSorties } from '../../textes/accueil.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { fr } from '../../textes/francais.ts';
import { DANS_L_EXEMPLE } from '../../textes/lancement.ts';
import { VIDE } from '../../textes/videos.ts';
import { QuitterExemple } from '../lancement/QuitterExemple.tsx';
import { LigneVideo } from '../videos/LigneVideo.tsx';
import { AConfirmer } from './AConfirmer.tsx';
import { ARegarder } from './ARegarder.tsx';
import { Bande } from './Bande.tsx';
import { aFinir, pretes, recentes, resumeManques, sortiesAccueil } from './choix.ts';
import { ElleAFait } from './ElleAFait.tsx';
import { ElleDemande } from './ElleDemande.tsx';
import { GroupeSorties } from './GroupeSorties.tsx';
import { SansVideo } from './SansVideo.tsx';
import '../videos/videos.css';
import './accueil.css';

const CARTES_MAX = 20;
const LIGNES = 6;

export function Accueil() {
	const maintenant = useMaintenant();
	const demarrage = useLecture({ type: 'demarrage' }).donnees;
	const { donnees: videos = [], etat, reessayer } = useVideos();
	const { donnees: toutes = [] } = useLecture({ type: 'videos' });
	const dossier = useDossier();
	// Elle ne retient pas la page : sa ligne, rare, vient en dernier.
	const { donnees: elements = [] } = useLecture({ type: 'bibliotheque' });
	const { donnees: questions = [] } = useLecture({ type: 'questions' });
	const { donnees: actions = [] } = useLecture({ type: 'historique', video: null });
	const dIci = ({ video }: ActionPassee) => dossier === null || video === null || videos.some(({ id }) => id === video);
	const listes = demarrage?.atelier?.fiche.listes ?? [];
	const finir = aFinir(videos, listes);
	const aDater = pretes(videos, listes);
	const dernieres = recentes(videos).slice(0, LIGNES);
	const { aConfirmer, aVenir, passees } = sortiesAccueil(videos, maintenant);
	return (
		<Ecran titre={TITRES.accueil} sousTitre={aujourdhui(maintenant)} outils={<RechercheGlobale />}>
			{demarrage?.atelier?.exemple && <Bandeau icone={Sprout} texte={DANS_L_EXEMPLE} action={<QuitterExemple />} />}
			<div className="accueil">
				{/* Un dossier absent se dit même quand les vidéos ne se lisent pas, mais jamais avant elles : la page sauterait. */}
				{demarrage && (etat.confirme || etat.erreur) && <ARegarder demarrage={demarrage} videos={videos} elements={elements} />}
				{/* Même sans vidéo : une IA peut avoir commencé avant elles. */}
				{/* Toutes ses questions, quel que soit le dossier : elle attend la réponse. */}
				{etat.confirme && <ElleDemande questions={questions} videos={toutes} />}
				{etat.confirme && <ElleAFait actions={actions.filter(dIci)} maintenant={maintenant} />}
				<Zone etat={etat} vide={videos.length === 0} reessayer={reessayer} siVide={<SansVideo />}>
					<AConfirmer sorties={aConfirmer} maintenant={maintenant} />
					<Groupe nom={TITRES.finir} memoire="accueil-finir" resume={resumeManques(finir)} action={finir.length > 0 && <a className="tout-voir" href={lien('videos/finir')}>{TOUT_VOIR}</a>}>
						{finir.length > 0 ? <Bande nom={TITRES.finir} videos={finir.slice(0, CARTES_MAX)} listes={listes} /> : <p className="discret">{fr(VIDE.finir)}</p>}
					</Groupe>
					{aDater.length > 0 && (
						<Groupe nom={TITRES.pretes} memoire="accueil-pretes" action={<a className="tout-voir" href={lien('videos/pretes')}>{TOUT_VOIR}</a>}>
							<Bande nom={TITRES.pretes} videos={aDater.slice(0, CARTES_MAX)} listes={listes} />
						</Groupe>
					)}
					<GroupeSorties nom={SEPT_JOURS} memoire="accueil-a-venir" resume={aVenir.length > 0 ? resumeSorties(aVenir.length, aVenir[0].le, maintenant) : undefined} sorties={aVenir} maintenant={maintenant} />
					<GroupeSorties nom={DERNIERES_SORTIES} memoire="accueil-sorties" sorties={passees.slice(0, LIGNES)} maintenant={maintenant} />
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
