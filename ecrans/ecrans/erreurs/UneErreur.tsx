// Une erreur notée : sa phrase, son exemple, comment et pour qui elle se vérifie, et combien de fois elle est revenue.
import { Ellipsis } from 'lucide-react';
import { useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Etat } from '../../composants/Etat.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { lienInstant } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import type { Fait } from '../../plateforme/contrat/Fait.ts';
import type { LeconVue } from '../../plateforme/contrat/LeconVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/erreurs.ts';
import { fr } from '../../textes/francais.ts';
import { horloge } from '../../textes/temps.ts';
import { NePlusRefaire } from './NePlusRefaire.tsx';

export function UneErreur({ vue: { lecon: { id, consigne }, exemple: titre, revenue_dans }, comptes, ajouter }: { vue: LeconVue; comptes: Compte[]; /** Où va le clavier quand la dernière s'en va. */ ajouter: () => HTMLElement | null }) {
	const ligne = useRef<HTMLLIElement>(null);
	const [modifie, setModifie] = useState(false);
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const { phrase, exemple, verification, compte, au_repos } = consigne;
	const faire = (texte: string, geste: () => Promise<Fait>, ensuite?: () => void) =>
		void geste().then((fait) => { direAvecAnnuler(texte, fait); ensuite?.(); }, (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	// Toute la consigne repart : on la relit, une annulation vient peut-être de la changer.
	const reposer = async () => {
		const actuelle = (await agir({ type: 'lecons' })).find(({ lecon }) => lecon.id === id)?.lecon.consigne ?? consigne;
		return agir({ type: 'ecrire_lecon', lecon: id, consigne: { ...actuelle, au_repos: !au_repos } });
	};
	const retirer = () => faire(T.RETIREE, () => agir({ type: 'retirer_lecon', lecon: id }), garderClavier(ligne.current!, [...chezLesVoisines(ligne.current!, '.bouton-menu'), ajouter()]));
	const instant = exemple && horloge(exemple.instant_s);
	return (
		<li ref={ligne} data-repos={au_repos || undefined}>
			<div className="erreur-notee">
				<p className="phrase texte-libre">{phrase}</p>
				{exemple && instant && (titre === null
					? <p className="discret petit">{fr(T.EXEMPLE_PARTI)}</p>
					: <a className="petit" href={lienInstant(exemple.video, exemple.instant_s)}>{fr(T.exemple(titre, instant))}</a>)}
				<p className="discret petit">{fr(T.porteSur(T.direVerification(verification), compte === null ? T.TOUTES : (comptes.find((un) => un.id === compte)?.nom ?? T.COMPTE_RETIRE)))}</p>
			</div>
			{au_repos ? <Etat genre="neutre" texte={T.AU_REPOS} /> : <Etat genre={revenue_dans.length === 0 ? 'neutre' : 'manque'} texte={T.revenueDans(revenue_dans.length)} />}
			<Menu nom={T.ACTIONS} icone={Ellipsis} sections={[{ entrees: [
				{ cle: 'changer', texte: T.CHANGER, faire: () => setModifie(true) },
				{ cle: 'repos', texte: au_repos ? T.REPRENDRE : T.REPOSER, faire: () => faire(au_repos ? T.REPRISE : T.MISE_AU_REPOS, reposer) },
				{ cle: 'retirer', texte: T.RETIRER, faire: retirer },
			] }]} />
			{modifie && <NePlusRefaire lecon={id} depart={consigne} fermer={() => setModifie(false)} />}
		</li>
	);
}
