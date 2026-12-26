// Ce que les sorties ont fait sur les réseaux : une mesure en graphique, toutes en tableau.
import { Logo } from '../../composants/Logo.tsx';
import { ChartNoAxesColumn } from 'lucide-react';
import { Capsule } from '../../composants/Capsule.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { noterParametres } from '../../coquille/route.ts';
import { useEtroit } from '../../coquille/useEtroit.ts';
import { useVideos } from '../../donnees/dossierChoisi.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import * as T from '../../textes/chiffres.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { RESEAUX } from '../../textes/francais.ts';
import { useAccesMetricool } from '../metricool/accesMetricool.tsx';
import { Graphique } from './Graphique.tsx';
import { depuis, lignesDe, type Periode } from './lignes.ts';
import { TableauChiffres } from './TableauChiffres.tsx';
import './chiffres.css';

const PERIODES: Periode[] = ['30', '90', '365', 'tout'];
const MESURES = Object.keys(T.MESURES) as T.Mesure[];
/** La valeur de l'adresse si elle est connue, sinon celle par défaut. */
const parmi = <V extends string>(valeurs: V[], lue: string | null, defaut: V): V => valeurs.find((une) => une === lue) ?? defaut;

export function Chiffres({ parametres }: { parametres: URLSearchParams }) {
	const chiffres = useLecture({ type: 'chiffres' });
	const videos = useVideos();
	const maintenant = useMaintenant();
	const metricool = useAccesMetricool({ enIcone: useEtroit() });
	const lignes = lignesDe(chiffres.donnees ?? [], videos.donnees ?? []);
	// Les deux lectures font un seul écran : « aucune sortie » ne se dit pas avant que les vidéos soient là.
	const etat = { confirme: chiffres.etat.confirme && videos.etat.confirme, lent: chiffres.etat.lent || videos.etat.lent, erreur: chiffres.etat.erreur ?? videos.etat.erreur };
	const reessayer = () => { chiffres.reessayer(); videos.reessayer(); };

	const periode = parmi(PERIODES, parametres.get('periode'), '90');
	const mesure = parmi(MESURES, parametres.get('mesure'), 'vues');
	const sorties = new Map<Reseau, number>();
	for (const { reseau } of lignes) sorties.set(reseau, (sorties.get(reseau) ?? 0) + 1);
	const reseaux = [...sorties.keys()].sort((a, b) => sorties.get(b)! - sorties.get(a)!);
	const reseau = parmi(reseaux, parametres.get('reseau'), reseaux[0]);
	const debut = depuis(periode, lignes.filter((ligne) => ligne.reseau === reseau), maintenant);
	const montrees = lignes.filter((ligne) => ligne.reseau === reseau && Date.parse(ligne.le) >= debut);

	return (
		<Ecran titre={TITRES.chiffres} outils={<>{metricool.bouton}<RechercheGlobale /></>}>
			{metricool.bandeau}
			<Zone etat={etat} vide={lignes.length === 0} reessayer={reessayer} siVide={<Message icone={ChartNoAxesColumn} texte={T.AUCUNE_SORTIE} action={metricool.proposer} />}>
				<div className="chiffres">
					<div className="choix-chiffres">
						<Capsule nom={T.PERIODE} valeur={periode} quand={(suite) => noterParametres({ periode: suite })} choix={PERIODES.map((valeur) => ({ valeur, texte: T.PERIODES[valeur] }))} />
						{reseaux.length > 1 && <Menu nom={T.RESEAU} texte={RESEAUX[reseau]} avant={<Logo de={reseau} />} sections={[{ unSeul: true, entrees: reseaux.map((un) => ({ cle: un, texte: RESEAUX[un], avant: <Logo de={un} />, coche: un === reseau, faire: () => noterParametres({ reseau: un }) })) }]} />}
						<Menu nom={T.MESURE} texte={T.MESURES[mesure].nom} sections={[{ unSeul: true, entrees: MESURES.map((une) => ({ cle: une, texte: T.MESURES[une].nom, coche: une === mesure, faire: () => noterParametres({ mesure: une }) })) }]} />
					</div>
					{montrees.length === 0 ? <Message icone={ChartNoAxesColumn} texte={T.RIEN_SUR_LA_PERIODE} /> : (
						<>
							<div className="graphiques"><Graphique key={`${reseau}/${mesure}/${periode}`} reseau={reseau} mesure={mesure} lignes={montrees} depuis={debut} jusque={maintenant} /></div>
							<TableauChiffres lignes={montrees} />
						</>
					)}
				</div>
			</Zone>
			{metricool.feuille}
		</Ecran>
	);
}
