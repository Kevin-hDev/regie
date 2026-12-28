// Écouter la vidéo : la langue et le bouton, ou ce qui manque pour le faire.
import { AudioLines, Unplug, VolumeX } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { AvanceeTravail, BoutonTravail } from '../../../composants/SuiviTravail.tsx';
import { Message, Zone } from '../../../composants/Zone.tsx';
import { useLecture, type Lu } from '../../../donnees/useLecture.ts';
import type { SuiviTravail } from '../../../donnees/useTravail.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Langue } from '../../../plateforme/contrat/Langue.ts';
import type { SansEcoute } from '../../../plateforme/contrat/SansEcoute.ts';
import { RENONCER } from '../../../textes/composants.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/paroles.ts';
import { Modele } from './Modele.tsx';

type Props = { video: Id; outil: Lu<'outil_ecoute'>; empeche: SansEcoute | null; travail: SuiviTravail; /** Referme sans rien lancer. null : cette vidéo n'a pas encore de paroles. */ renoncer: (() => void) | null };

export function Ecouter({ video, outil: { donnees: outil, etat, reessayer }, empeche, travail, renoncer }: Props) {
	// Rien de choisi ici : la langue parlée d'habitude.
	const [choisie, setLangue] = useState<Langue | null>();
	const habituelle = useLecture({ type: 'preferences' }).donnees?.preferences.langue_parlee ?? null;
	const langue = choisie === undefined ? habituelle : choisie;
	const { enRoute } = travail;
	const refermer = renoncer !== null && !enRoute && <Bouton onClick={renoncer}>{RENONCER}</Bouton>;
	if (empeche !== null && !enRoute) return <Message icone={VolumeX} texte={T.sansEcoute(empeche)} action={refermer} />;
	const entree = (cle: Langue | null, texte: string) => ({ cle: cle ?? '', texte, coche: langue === cle, faire: () => setLangue(cle) });
	const langues = (Object.keys(T.LANGUES) as Langue[]).map((une) => entree(une, T.LANGUES[une]));
	const ecouter = (
		<div className="ecouter-video">
			<p>{fr(renoncer === null ? T.AVANT_D_ECOUTER : T.AVANT_DE_REECOUTER)}</p>
			<AvanceeTravail travail={travail} nom={T.ECOUTE} />
			{!enRoute && <div className="langue"><span className="discret" aria-hidden>{T.LANGUE}</span><Menu nom={T.LANGUE} texte={langue === null ? T.LANGUE_SEULE : T.LANGUES[langue]} sections={[{ unSeul: true, entrees: [entree(null, T.LANGUE_SEULE), ...langues] }]} /></div>}
			<div className="boutons">
				<BoutonTravail travail={travail} icone={AudioLines} lancer={() => travail.lancer({ type: 'ecouter', video, langue })}>{renoncer === null ? T.ECOUTER : T.REMPLACER}</BoutonTravail>
				{refermer}
			</div>
			<p className="discret petit">{fr(T.PEUT_SE_TROMPER)}</p>
		</div>
	);
	// Une écoute en route se montre et s'arrête, quoi qu'il manque pour la suivante.
	const pret = enRoute || (outil?.programme && outil.modele.etat.type === 'pret');
	return (
		<Zone etat={etat} vide={outil === undefined && !enRoute} siVide={null} reessayer={reessayer}>
			{pret ? ecouter : outil?.programme === false ? <Message icone={Unplug} texte={T.SANS_PROGRAMME} action={refermer} /> : outil && <><Modele outil={outil} />{refermer}</>}
		</Zone>
	);
}
