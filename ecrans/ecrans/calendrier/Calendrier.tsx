// Le calendrier : ce qui est sorti, ce qui va sortir, et de quoi y poser une vidéo.
import { CalendarPlus, ChevronLeft, ChevronRight } from 'lucide-react';
import { useMemo, useState } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { Capsule } from '../../composants/Capsule.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { noterParametres } from '../../coquille/route.ts';
import { useEtroit, useSerre } from '../../coquille/useEtroit.ts';
import { lirePreference, noterPreference } from '../../donnees/preferences.ts';
import { sortiesDe } from '../../donnees/sorties.ts';
import { useVideos } from '../../donnees/dossierChoisi.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import { useSorties } from '../../donnees/useSorties.ts';
import { majuscule } from '../../textes/accueil.ts';
import * as T from '../../textes/calendrier.ts';
import { fr } from '../../textes/francais.ts';
import { ajouterJours, ajouterMois, estJour, joursAffiches, memeMois, type Jour, type Periode } from '../../textes/jours.ts';
import { POSER, nombreSorties } from '../../textes/sorties.ts';
import { cleJour } from '../../textes/temps.ts';
import { useAccesMetricool } from '../metricool/accesMetricool.tsx';
import { Poser } from '../sorties/Poser.tsx';
import '../videos/videos.css';
import { Grille } from './Grille.tsx';
import './calendrier.css';

const CHOIX = (Object.keys(T.PERIODES) as Periode[]).map((valeur) => ({ valeur, texte: T.PERIODES[valeur] }));

export function Calendrier({ parametres }: { parametres: URLSearchParams }) {
	const { donnees: videos, etat, reessayer } = useVideos();
	const sorties = useMemo(() => sortiesDe(videos ?? []), [videos]);
	const maintenant = useMaintenant();
	const { planifier, enRoute } = useSorties();
	const [periode, setPeriode] = useState<Periode>(() => (lirePreference('calendrier-periode') === 'semaine' ? 'semaine' : 'mois'));
	const [pose, setPose] = useState<{ jour?: Jour } | null>(null);
	const etroit = useEtroit();
	const aujourdhui = cleJour(maintenant);
	const demande = parametres.get('jour');
	const jour = estJour(demande) ? demande : aujourdhui;
	const montrer = (vers: Jour) => noterParametres({ jour: vers === aujourdhui ? null : vers });
	const avancer = (sens: 1 | -1) => montrer(periode === 'mois' ? ajouterMois(jour, sens) : ajouterJours(jour, 7 * sens));
	const affiches = joursAffiches(jour, periode);
	// Les jours des mois voisins se voient, mais le titre ne parle que de ce mois.
	const comptees = sorties.map(({ le }) => cleJour(le)).filter((un) => (periode === 'mois' ? memeMois(un, jour) : affiches.includes(un)));
	const surAujourdhui = periode === 'mois' ? memeMois(aujourdhui, jour) : affiches.includes(aujourdhui);
	const metricool = useAccesMetricool({ enIcone: useSerre() });
	const outils = (
		<>
			{metricool.bouton}
			{etroit ? <BoutonIcone icone={CalendarPlus} nom={POSER} onClick={() => setPose({})} /> : <Bouton icone={CalendarPlus} onClick={() => setPose({})}>{POSER}</Bouton>}
			<Bouton aria-disabled={surAujourdhui || undefined} onClick={() => montrer(aujourdhui)}>{T.AUJOURDHUI}</Bouton>
			<div className="avant-apres">
				<BoutonIcone icone={ChevronLeft} nom={T.AVANT[periode]} onClick={() => avancer(-1)} />
				<BoutonIcone icone={ChevronRight} nom={T.APRES[periode]} onClick={() => avancer(1)} />
			</div>
			<Capsule nom={T.PERIODE} valeur={periode} choix={CHOIX} quand={(suivante) => { noterPreference('calendrier-periode', suivante); setPeriode(suivante); }} />
		</>
	);
	return (
		<Ecran titre={majuscule(T.nomPeriode(jour, periode, aujourdhui))} sousTitre={videos && nombreSorties(comptees.length)} outils={outils} className="calendrier defile">
			{metricool.bandeau}
			<Zone etat={etat} vide={videos === undefined} siVide={null} reessayer={reessayer}>
				{sorties.length === 0 && <p className="aide discret">{fr(T.VIDE)}</p>}
				<Grille sorties={sorties} jour={jour} periode={periode} maintenant={maintenant} montrer={montrer} poser={(un) => setPose({ jour: un })} planifier={planifier} enRoute={enRoute} />
			</Zone>
			{metricool.feuille}
			{pose && <Poser jour={pose.jour} quandFerme={() => setPose(null)} />}
		</Ecran>
	);
}
