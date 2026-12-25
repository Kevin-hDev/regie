// Les erreurs à ne plus refaire, toutes réunies.
import { Plus, ShieldAlert } from 'lucide-react';
import { useRef, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import { TITRES } from '../../textes/ecrans.ts';
import * as T from '../../textes/erreurs.ts';
import { NePlusRefaire } from './NePlusRefaire.tsx';
import { UneErreur } from './UneErreur.tsx';
import './erreurs.css';

export function Erreurs() {
	const { donnees, etat, reessayer } = useLecture({ type: 'lecons' });
	const { donnees: demarrage } = useLecture({ type: 'demarrage' });
	const [ajoute, setAjoute] = useState(false);
	const plus = useRef<HTMLButtonElement>(null);
	const comptes = demarrage?.atelier?.fiche.comptes ?? [];
	return (
		<Ecran titre={TITRES.erreurs} outils={<><Bouton ref={plus} icone={Plus} aria-label={T.AJOUTER_UNE_ERREUR} onClick={() => setAjoute(true)}>{T.AJOUTER}</Bouton><RechercheGlobale /></>}>
			<Zone etat={etat} vide={!donnees?.length} reessayer={reessayer} siVide={<Message icone={ShieldAlert} texte={T.VIDE} />}>
				<ul className="erreurs-notees" aria-label={T.LISTE}>{donnees?.map((vue) => <UneErreur key={vue.lecon.id} vue={vue} comptes={comptes} ajouter={() => plus.current} />)}</ul>
			</Zone>
			{ajoute && <NePlusRefaire depart={{}} fermer={() => setAjoute(false)} />}
		</Ecran>
	);
}
