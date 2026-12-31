import { useLayoutEffect, useRef } from 'react';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import type { Demarrage } from '../../plateforme/contrat/Demarrage.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { APropos } from './APropos.tsx';
import type { Categorie } from './categories.ts';
import { ChoixCategorie } from './ChoixCategorie.tsx';
import { ChoixTheme } from './ChoixTheme.tsx';
import { Comptes } from './Comptes.tsx';
import { ConnecterIa } from './ConnecterIa.tsx';
import { Connexions } from './Connexions.tsx';
import { DemarrageFermeture } from './DemarrageFermeture.tsx';
import { DossierRegie } from './DossierRegie.tsx';
import { Dossiers } from './Dossiers.tsx';
import { DroitsIa } from './DroitsIa.tsx';
import { Ecoute } from './Ecoute.tsx';
import { Etapes } from './Etapes.tsx';
import { Historique } from './Historique.tsx';
import { Journal } from './Journal.tsx';
import { Langue } from './Langue.tsx';
import { Notifications } from './Notifications.tsx';
import { PlaceDisque } from './PlaceDisque.tsx';
import { Sauvegardes } from './Sauvegardes.tsx';
import { SemaineHeure } from './SemaineHeure.tsx';
import { TailleTexte } from './TailleTexte.tsx';
import { ZonesReseaux } from './ZonesReseaux.tsx';
import './reglages.css';

type Atelier = NonNullable<Demarrage['atelier']>;

function Contenu({ categorie, demarrage, atelier }: { categorie: Categorie; demarrage: Demarrage; atelier: Atelier }) {
	switch (categorie) {
		case 'general': return <><Langue /><DemarrageFermeture /><Notifications /><SemaineHeure /></>;
		case 'apparence': return <><ChoixTheme /><TailleTexte /></>;
		case 'dossiers': return <><Dossiers sources={atelier.sources} atelier={atelier.lieu} /><DossierRegie demarrage={demarrage} /><Sauvegardes exemple={atelier.exemple} ratee={demarrage.sauvegarde_ratee} /><PlaceDisque /></>;
		case 'comptes': return <><Comptes comptes={atelier.fiche.comptes} /><ZonesReseaux /></>;
		case 'videos': return <><Etapes listes={atelier.fiche.listes} vide={demarrage.modeles.find(({ modele }) => modele === 'vide')?.liste} /><Ecoute /></>;
		case 'connexions': return <Connexions />;
		case 'ia': return <><ConnecterIa /><DroitsIa /></>;
		case 'version': return <><Historique /><Journal /><APropos version={demarrage.version_appli} /></>;
	}
}

export function Reglages({ categorie }: { categorie: Categorie }) {
	const { donnees, etat, reessayer } = useLecture({ type: 'demarrage' });
	const page = useRef<HTMLDivElement>(null);
	// Une autre catégorie se lit depuis le haut, même quand la précédente était longue.
	useLayoutEffect(() => { page.current?.closest('main')?.scrollTo(0, 0); }, [categorie]);
	return (
		<Ecran titre={TITRES.reglages} outils={<RechercheGlobale />}>
			<div className="page-reglages" ref={page}>
				<div className="reglages-cote-a-cote">
					<ChoixCategorie choisie={categorie} />
					<Zone etat={etat} vide={!donnees?.atelier} siVide={null} reessayer={reessayer}>
						{donnees?.atelier && <div className="reglages" key={categorie}><Contenu categorie={categorie} demarrage={donnees} atelier={donnees.atelier} /></div>}
					</Zone>
				</div>
			</div>
		</Ecran>
	);
}
