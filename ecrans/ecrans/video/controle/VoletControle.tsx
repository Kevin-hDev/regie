// Le contrôle avant publication : une réponse, pour qui, puis les points, ce qui reste d'abord.
import { useId, useRef, useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../../composants/clavier.ts';
import { Message, Zone } from '../../../composants/Zone.tsx';
import { useLecture } from '../../../donnees/useLecture.ts';
import type { Controle } from '../../../plateforme/contrat/Controle.ts';
import type { Reseau } from '../../../plateforme/contrat/Reseau.ts';
import type { Sujet } from '../../../plateforme/contrat/Sujet.ts';
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import * as T from '../../../textes/controle.ts';
import { fr } from '../../../textes/francais.ts';
import { enleverZones } from '../../../textes/zones.ts';
import type { Onglet } from '../Onglets.tsx';
import { Laisser } from './Laisser.tsx';
import { Planche } from './Planche.tsx';
import { Point, type GestesPoint } from './Point.tsx';
import { cleSujet, nomSujet, parUrgence } from './points.ts';
import { PourQui } from './PourQui.tsx';
import { Reponse } from './Reponse.tsx';
import { useAnalyse } from './useAnalyse.ts';
import { useClavierSuivi } from './useClavierSuivi.ts';
import { useJuger } from './useJuger.ts';
import './controle.css';

type Props = {
	detail: VideoDetail; ouvrirVolet: (volet: Onglet) => void; /** null : la vidéo ne se lit pas ici. */ montrer: ((secondes: number) => void) | null;
	zones: Reseau | null; /** Les zones d'un réseau, sur la vidéo du lecteur ; null les enlève. */ poserZones: (reseau: Reseau | null) => void;
};

function Contenu({ detail, controle, ouvrirVolet, montrer, zones, poserZones }: Props & { controle: Controle }) {
	const { fiche } = detail;
	const id = useId();
	const zone = useRef<HTMLDivElement>(null);
	const { donnees: demarrage, etat, reessayer } = useLecture({ type: 'demarrage' });
	const { donnees: videos } = useLecture({ type: 'videos' });
	const analyse = useAnalyse(fiche.id);
	const { juger, enCours } = useJuger(fiche.id, controle.points);
	const [laisse, setLaisse] = useState<Sujet | null>(null);
	const [regarde, setRegarde] = useState(false);
	useClavierSuivi(zone);
	const comptes = demarrage?.atelier?.fiche.comptes ?? [];
	const lecons = demarrage?.atelier?.fiche.lecons ?? [];
	const compte = comptes.find((un) => un.id === controle.compte) ?? null;
	const points = parUrgence(controle.points.filter(({ sujet }) => sujet.type !== 'compte'));
	const gestes: GestesPoint = {
		juger: (sujet, verdict, ligne) => {
			const rendre = garderClavier(ligne, [...chezLesVoisines(ligne, '.bouton'), ligne as HTMLElement]);
			void juger(sujet, verdict).then((note) => { if (note) rendre(); });
		},
		laisser: setLaisse, montrer, regarder: () => setRegarde(true),
		remedier: (remede) => (remede === 'mesurer' ? analyse.verifier() : ouvrirVolet(remede)),
	};
	const enlever = ({ currentTarget }: { currentTarget: Element }) => {
		const ligne = zone.current?.querySelector<HTMLElement>('[data-cle="zones"]');
		garderClavier(currentTarget, [ligne?.querySelector<HTMLElement>('.bouton'), ligne])();
		poserZones(null);
	};
	return (
		<div ref={zone} className="volet-controle">
			<Reponse controle={controle} analyse={analyse} />
			<Zone etat={etat} vide={demarrage === undefined} siVide={null} reessayer={reessayer}>
				<PourQui video={fiche.id} note={fiche.controle} controle={controle} comptes={comptes} />
			</Zone>
			{zones !== null && <Bouton onClick={enlever}>{enleverZones(T.nomReseau(zones, compte))}</Bouton>}
			<section aria-labelledby={id}>
				<h3 id={id}>{fr(T.POINTS)}</h3>
				<ul className="points">
					{points.map((point) => <Point key={cleSujet(point.sujet)} point={point} compte={compte} lecons={lecons} videos={videos ?? null} gestes={gestes} mesurable={controle.analyse === 'faite'} />)}
				</ul>
			</section>
			{laisse && <Laisser nom={nomSujet(laisse, lecons)} enCours={enCours} fermer={() => setLaisse(null)} valider={(raison) => juger(laisse, 'ecarte', raison)} />}
			{regarde && <Planche detail={detail} compte={compte} vises={controle.reseaux.map(({ reseau }) => reseau)} notable={points.some(({ sujet, pour }) => sujet.type === 'zones' && pour !== null)} enCours={enCours} fermer={() => setRegarde(false)} juger={(verdict) => juger({ type: 'zones' }, verdict)} poser={(reseau) => { setRegarde(false); poserZones(reseau); }} />}
		</div>
	);
}

export function VoletControle(props: Props) {
	const { controle } = props.detail;
	return controle === null ? <Message texte={T.PAS_EN_COURS} /> : <Contenu {...props} controle={controle} />;
}
