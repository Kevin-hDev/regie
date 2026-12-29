// La police d'un texte, chaque nom précédé de son dessin ; celles de l'utilisateur s'ajoutent et se retirent d'ici.
import { useEffect } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { Bandeau } from '../../../composants/Zone.tsx';
import { chargerPolice, SECOURS } from '../../../montage/chargerPolices.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { REESSAYER } from '../../../textes/etats.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/montageDessus.ts';
import { usePolices } from '../usePolices.ts';
import './dessus.css';

type Props = { valeur: Id; quand: (police: Id) => void };

export function ChoixPolice({ valeur, quand }: Props) {
	const { polices, ajoutees, etat: { confirme, erreur }, reessayer, ajouter, retirer } = usePolices();
	useEffect(() => { for (const { cle, adresse } of polices) void chargerPolice(cle, adresse); }, [polices]);
	// Une police retirée ne se dessine plus : le texte s'écrit dans celle de secours, et c'est elle qu'on nomme.
	// Tant que les siennes ne sont pas lues, on ne sait pas si elle a été retirée : on ne nomme rien.
	const choisie = polices.find(({ cle }) => cle === valeur) ?? (confirme ? polices.find(({ cle }) => cle === SECOURS) : undefined);
	const sienne = ajoutees.find(({ cle }) => cle === valeur);
	const gestes = [
		{ cle: 'ajouter', texte: T.AJOUTER_POLICE, faire: () => void ajouter().then((neuve) => { if (neuve !== null) quand(neuve); }) },
		...(sienne === undefined ? [] : [{ cle: 'retirer', texte: T.RETIRER_POLICE, faire: () => retirer(sienne.cle) }]),
	];
	return (
		<>
			{erreur && <Bandeau texte={erreur.message} action={<Bouton onClick={reessayer}>{REESSAYER}</Bouton>} />}
			<div className="ligne-menu">
				<span className="discret">{fr(T.POLICE)}</span>
				<Menu nom={T.POLICE} texte={choisie?.nom ?? ''} sections={[
					{ unSeul: true, entrees: polices.map(({ cle, nom }) => ({ cle: `police-${cle}`, texte: nom, coche: cle === choisie?.cle, avant: <span className="dessin-police" style={{ fontFamily: `"${cle}"` }} aria-hidden>Ag</span>, faire: () => quand(cle) })) },
					{ entrees: gestes },
				]} />
			</div>
		</>
	);
}
