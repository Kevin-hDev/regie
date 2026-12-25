// Ce qui est dit dans la vidéo : l'écouter, le lire en la suivant, le corriger, l'exporter en sous-titres.
import { useIsFetching } from '@tanstack/react-query';
import { History } from 'lucide-react';
import { useRef, useState } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import { useRelais } from '../../../composants/clavier.ts';
import { Bandeau, Zone } from '../../../composants/Zone.tsx';
import { cleDe } from '../../../donnees/cles.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import { useTravail } from '../../../donnees/useTravail.ts';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/paroles.ts';
import { Ecouter } from './Ecouter.tsx';
import { Exporter } from './Exporter.tsx';
import { ListeParoles } from './ListeParoles.tsx';
import './paroles.css';

export function VoletParoles({ video, lecteur, lisible, vise }: { video: Id; lecteur: Lecteur; lisible: boolean; vise: number }) {
	const { donnees: paroles, etat, reessayer } = useLecture({ type: 'paroles', video });
	const outil = useLecture({ type: 'outil_ecoute' });
	const suivi = useTravail('ecoute', video);
	const dire = useAvis();
	const ecoute = paroles?.ecoute ?? null;
	// La première est finie, mais ses paroles se lisent encore : « Écouter la vidéo » ne reparaît pas entre les deux.
	const relit = useIsFetching({ queryKey: cleDe({ type: 'paroles', video }) }) > 0 && ecoute === null && suivi.etat?.type === 'fini';
	const travail = { ...suivi, enRoute: suivi.enRoute || relit };
	/** null : ouvert seulement pour dire pourquoi la dernière écoute a raté. */
	const [refaire, setRefaire] = useState<boolean | null>(null);
	const ouvert = ecoute === null || travail.enRoute || (refaire ?? travail.erreur !== null);

	const zone = useRef<HTMLDivElement>(null);
	const relais = useRelais(zone, '.reecouter');
	const reecouter = <Bouton genre="lien" className="reecouter" aria-expanded={ouvert} onClick={() => setRefaire(!ouvert)}>{T.REECOUTER}</Bouton>;
	return (
		<div ref={zone} className="volet-paroles" {...relais}>
			<Zone etat={etat} vide={paroles === undefined} siVide={null} reessayer={reessayer}>
				{ecoute?.d_avant && <Bandeau icone={History} texte={T.D_AVANT} action={reecouter} />}
				{ecoute !== null && ecoute.phrases.length > 0 && <Exporter video={video} />}
				{ecoute !== null && (
					<div className="ecoutees">
						<p className="discret petit">{fr(ecoute.phrases.length === 0 ? T.PERSONNE : T.ecoutees(ecoute.langue, ecoute.ecoutees_le))}</p>
						{!ecoute.d_avant && reecouter}
					</div>
				)}
				{paroles && ouvert && <Ecouter video={video} outil={outil} empeche={paroles.empeche} travail={{ ...travail, lancer: (demande) => {
					setRefaire(null);
					// Réécouter périme l'« Annuler » d'une correction encore à l'écran : ⌘Z le presserait, au lieu de rendre les paroles d'avant.
					if (ecoute !== null) dire('');
					travail.lancer(demande);
				} }} renoncer={ecoute && (() => setRefaire(false))} />}
				{ecoute !== null && <ListeParoles video={video} phrases={ecoute.phrases} lecteur={lecteur} lisible={lisible} vise={vise} />}
			</Zone>
		</div>
	);
}
