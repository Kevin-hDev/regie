// La police d'un texte, rangée par familles et cherchable ; celles de l'utilisateur s'ajoutent et se retirent d'ici.
import { useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Recherche } from '../../../composants/Champ.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { Bandeau } from '../../../composants/Zone.tsx';
import { SECOURS } from '../../../montage/chargerPolices.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { REESSAYER } from '../../../textes/etats.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/montageDessus.ts';
import { AUCUNE, CHERCHER } from '../../../textes/polices.ts';
import { usePolices } from '../usePolices.ts';
import { sectionsPolices } from './ListePolices.tsx';
import './dessus.css';

type Props = { valeur: Id; quand: (police: Id) => void };

export function ChoixPolice({ valeur, quand }: Props) {
	const { polices, ajoutees, etat: { confirme, erreur }, reessayer, ajouter, retirer } = usePolices();
	const [recherche, setRecherche] = useState('');
	// Une police retirée ne se dessine plus : le texte s'écrit dans celle de secours, et c'est elle qu'on nomme.
	// Tant que les siennes ne sont pas lues, on ne sait pas si elle a été retirée : on ne nomme rien.
	const choisie = polices.find(({ cle }) => cle === valeur) ?? (confirme ? polices.find(({ cle }) => cle === SECOURS) : undefined);
	const sienne = ajoutees.find(({ cle }) => cle === valeur);
	const gestes = [
		{ cle: 'ajouter', texte: T.AJOUTER_POLICE, faire: () => void ajouter().then((neuve) => { if (neuve !== null) quand(neuve); }) },
		...(sienne === undefined ? [] : [{ cle: 'retirer', texte: T.RETIRER_POLICE, faire: () => retirer(sienne.cle) }]),
	];
	const sections = sectionsPolices({ ajoutees, choisie: choisie?.cle, recherche, gestes, quand });
	return (
		<>
			{erreur && <Bandeau texte={erreur.message} action={<Bouton onClick={reessayer}>{REESSAYER}</Bouton>} />}
			<div className="ligne-menu">
				<span className="discret">{fr(T.POLICE)}</span>
				<Menu nom={T.POLICE} texte={choisie?.nom ?? ''} sections={sections} auClic={() => setRecherche('')} entete={(
					<>
						<Recherche locale nom={CHERCHER} valeur={recherche} quand={setRecherche} />
						{sections.length === 0 && <p role="status" className="discret petit">{fr(AUCUNE)}</p>}
					</>
				)} />
			</div>
		</>
	);
}
