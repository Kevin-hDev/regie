// Ce qui écoute les paroles : le programme, et le modèle à installer.
import { Unplug } from 'lucide-react';
import { Bandeau, Zone } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import { PAROLES_ET_SOUS_TITRES, SANS_PROGRAMME } from '../../textes/paroles.ts';
import { Modele } from '../video/paroles/Modele.tsx';
import { HabitudesParoles } from './HabitudesParoles.tsx';

export function Ecoute() {
	const { donnees: outil, etat, reessayer } = useLecture({ type: 'outil_ecoute' });
	return (
		<section aria-label={PAROLES_ET_SOUS_TITRES}>
			<h2>{PAROLES_ET_SOUS_TITRES}</h2>
			<Zone etat={etat} vide={outil === undefined} siVide={null} reessayer={reessayer}>
				{outil?.programme === false && <Bandeau icone={Unplug} texte={SANS_PROGRAMME} />}
				{outil && <Modele outil={outil} />}
			</Zone>
			<HabitudesParoles />
		</section>
	);
}
