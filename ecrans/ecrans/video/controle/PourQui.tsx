// Le compte où la vidéo va sortir, et ses réseaux : chacun dit s'il est prêt, et se décoche pour cette vidéo.
import { Logo } from '../../../composants/Logo.tsx';
import { Settings } from 'lucide-react';
import { useId } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Etat } from '../../../composants/Etat.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { aller } from '../../../coquille/route.ts';
import { lienReglages } from '../../reglages/categories.ts';
import { aSonTour } from '../../../donnees/envois.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import type { Compte } from '../../../plateforme/contrat/Compte.ts';
import type { Controle } from '../../../plateforme/contrat/Controle.ts';
import type { ControleNote } from '../../../plateforme/contrat/ControleNote.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Reseau } from '../../../plateforme/contrat/Reseau.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import * as T from '../../../textes/controle.ts';
import { fr } from '../../../textes/francais.ts';
import { Constats } from './Constats.tsx';
import { reponseReseau, type Reponse } from './reponse.ts';

type Props = { video: Id; note: ControleNote; controle: Controle; comptes: Compte[] };
type Destination = Pick<ControleNote, 'compte' | 'sans'>;
const GENRES: Record<Reponse['genre'], 'fait' | 'manque' | 'neutre'> = { prete: 'fait', manque: 'manque', en_cours: 'neutre', pas_verifiee: 'neutre' };

export function PourQui({ video, note, controle, comptes }: Props) {
	const id = useId();
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation(video);
	const dire = useAvis();
	const compte = comptes.find((un) => un.id === controle.compte) ?? null;
	const point = controle.points.find(({ sujet }) => sujet.type === 'compte');
	const reseaux = Object.keys(compte?.reseaux ?? {}) as Reseau[];
	// Le moteur reçoit toute la destination : elle se calcule à son tour, sur ce qu'une annulation vient peut-être de rendre.
	const destiner = (suite: (actuelle: Destination) => Destination) => {
		aSonTour(video, async () => {
			const { compte: pour, sans } = (await agir({ type: 'video', video })).fiche.controle;
			return agir({ type: 'destiner', videos: [video], ...suite({ compte: pour, sans }) });
		}).then((fait) => direAvecAnnuler(T.DESTINATION_CHANGEE, fait), (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	};
	const garder = (reseau: Reseau, oui: boolean) => destiner(({ compte: pour, sans }) => ({ compte: pour, sans: oui ? sans.filter((un) => un !== reseau) : [...new Set([...sans, reseau])] }));
	return (
		<section aria-labelledby={id} data-cle="compte" tabIndex={-1}>
			<h3 id={id}>{fr(T.POUR_QUI)}</h3>
			{point && point.etat !== 'bon' && <Constats point={point} compte={compte} />}
			{comptes.length === 0 && <div className="boutons"><Bouton icone={Settings} onClick={() => aller(lienReglages('comptes'))}>{T.VERS_REGLAGES}</Bouton></div>}
			{comptes.length === 1 && compte && <p className="discret nom-compte">{fr(compte.nom)}</p>}
			{comptes.length > 1 && <Menu nom={T.COMPTE} texte={compte?.nom ?? T.CHOISIR_COMPTE} sections={[{ unSeul: true, entrees: comptes.map((un) => ({ cle: un.id, texte: un.nom, coche: un.id === compte?.id, faire: () => destiner(() => ({ compte: un.id, sans: [] })) })) }]} />}
			{compte && reseaux.length === 0 && <p className="discret">{fr(T.SANS_RESEAU_AU_COMPTE)}</p>}
			<ul className="reseaux-vises">
				{reseaux.map((reseau) => {
					const vise = controle.reseaux.find((un) => un.reseau === reseau);
					const reponse = vise && reponseReseau(controle, vise);
					return (
						<li key={reseau}>
							<Interrupteur avant={<Logo de={reseau} />} nom={T.nomReseau(reseau, compte)} valeur={!note.sans.includes(reseau)} quand={(oui) => garder(reseau, oui)} />
							{reponse && <Etat genre={GENRES[reponse.genre]} texte={reponse.texte} />}
						</li>
					);
				})}
			</ul>
		</section>
	);
}
