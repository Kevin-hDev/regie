// Les réponses automatiques en message privé, telles que l'outil de l'utilisateur les a : Régie les montre, elle n'en change aucune.
import { ListPlus, Send } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Etat } from '../../composants/Etat.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Liste } from '../../composants/Liste.tsx';
import { Poignee } from '../../composants/Poignee.tsx';
import { Bandeau, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { useEtroit } from '../../coquille/useEtroit.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import { virgules } from '../../langue/ponctuation.ts';
import type { AutomationVue } from '../../plateforme/contrat/AutomationVue.ts';
import * as T from '../../textes/automations.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { REESSAYER } from '../../textes/etats.ts';
import { fr } from '../../textes/francais.ts';
import { jour } from '../../textes/temps.ts';
import '../videos/videos.css';
import './automations.css';
import { DeuxFacons } from './DeuxFacons.tsx';
import { FeuilleFewchat } from './FeuilleFewchat.tsx';
import { Fiche } from './Fiche.tsx';
import { enService, nomEtat } from './etat.ts';
import { useFewchat } from './useFewchat.ts';

const AUCUNE: AutomationVue[] = [];

function Ligne(vue: AutomationVue) {
	const { nom, declencheurs, creee_le: creee } = vue.contenu;
	const mots = fr(virgules(declencheurs.map(T.depart)));
	return (
		<div className="ligne-automation" data-service={enService(vue)}>
			<Send className="icone petite" aria-hidden />
			<div className="nom"><b className="coupe">{nom}</b><p className="resume coupe discret">{mots}</p></div>
			<span className="large coupe discret">{mots}</span>
			<Etat genre={enService(vue) ? 'fait' : 'neutre'} texte={nomEtat(vue)} />
			<span className="large fin discret">{creee && jour(`${creee}T12:00`)}</span>
		</div>
	);
}

export function Automations() {
	const { donnees, etat, reessayer } = useLecture({ type: 'automations' });
	const { donnees: videos = [] } = useLecture({ type: 'videos' });
	const liste = donnees?.liste ?? AUCUNE;
	const fewchat = donnees?.fewchat;
	const lecture = useFewchat(fewchat);
	const maintenant = useMaintenant();
	const etroit = useEtroit();
	const [choisie, setChoisie] = useState<string | null>(null);
	const [feuille, setFeuille] = useState<'fiche' | 'remplir' | 'connecter' | null>(null);
	const fermer = () => setFeuille(null);
	const regardee = liste.find(({ cle }) => cle === choisie) ?? liste[0];
	const video = videos.find(({ id }) => id === regardee?.contenu.video);
	const apercu = !etroit && regardee !== undefined;
	const connecter = () => setFeuille('connecter');
	const facons = fewchat && <DeuxFacons fewchat={fewchat} lecture={lecture} connecter={connecter} />;
	const { refus } = lecture;
	// Mot de passe refusé, connexion terminée ou perdue : relire n'y changerait rien.
	const aReconnecter = refus?.code === 'demande_invalide' || refus?.code === 'introuvable';
	return (
		<Ecran titre={TITRES.automations} className="videos"
			sousTitre={fewchat && liste.length > 0 ? T.resume(liste.filter(enService).length, fewchat.lu_le, maintenant) : undefined}
			outils={<>{liste.length > 0 && <Bouton icone={ListPlus} onClick={() => setFeuille('remplir')}>{T.REMPLIR}</Bouton>}<RechercheGlobale /></>}>
			<div className="gauche">
				{refus !== null && <Bandeau texte={refus.message} action={aReconnecter ? <Bouton onClick={connecter}>{T.FEWCHAT.reconnecter}</Bouton> : <Bouton enCours={lecture.enRoute} onClick={lecture.relire}>{REESSAYER}</Bouton>} />}
				<Zone etat={etat} vide={liste.length === 0} reessayer={reessayer} siVide={<div className="remplir defile"><p>{fr(T.VIDE)}</p>{facons}</div>}>
					<Liste nom={TITRES.automations} defile elements={liste} cle={({ cle }) => cle} choisi={regardee?.cle ?? null} quandChoisi={setChoisie}
						ouvrirAuClic={etroit} quandOuvrir={etroit ? (cle) => { setChoisie(cle); setFeuille('fiche'); } : undefined} rendu={(une) => <Ligne {...une} />} />
				</Zone>
			</div>
			{apercu && <aside className="apercu defile detail" aria-label={T.APERCU}><h2>{regardee.contenu.nom}</h2><Fiche key={regardee.cle} vue={regardee} video={video} /></aside>}
			{apercu && <Poignee nom={T.LARGEUR_FICHE} garde="apercu" variable="--apercu" zone=".apercu" vers="gauche" min={220} max={520} />}
			{feuille === 'fiche' && regardee && <Feuille titre={regardee.contenu.nom} quandFerme={fermer}><div className="apercu detail"><Fiche vue={regardee} video={video} quandRetiree={fermer} /></div></Feuille>}
			{feuille === 'remplir' && <Feuille titre={T.REMPLIR} large quandFerme={fermer}><div className="remplir">{facons}</div></Feuille>}
			{feuille === 'connecter' && <FeuilleFewchat adresse={fewchat?.adresse ?? ''} quandFerme={fermer} />}
		</Ecran>
	);
}
