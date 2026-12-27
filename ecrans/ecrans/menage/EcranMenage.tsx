// Le ménage : Régie montre, tu coches. Rien n'est coché d'avance, et rien ne part sans le bouton.
import { useState } from 'react';
import { AvanceeTravail, BoutonTravail } from '../../composants/SuiviTravail.tsx';
import { Bandeau, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useTravail } from '../../donnees/useTravail.ts';
import { deuxPoints } from '../../langue/ponctuation.ts';
import type { Jetes } from '../../plateforme/contrat/Jetes.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { GENRES } from '../../textes/coquille.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/menage.ts';
import { Barre } from './Barre.tsx';
import { Restes } from './Restes.tsx';
import { bloquees, encoreLa } from './selection.ts';
import { Trouves } from './Trouves.tsx';
import './menage.css';

export function EcranMenage() {
	const { donnees, etat, reessayer } = useLecture({ type: 'menage' });
	const travail = useTravail('menage', null);
	const { agir, enCours } = useAction();
	const [coches, setCoches] = useState<ReadonlySet<string>>(new Set());
	const [jetes, setJetes] = useState<Jetes | null>(null);
	const [refus, setRefus] = useState<string | null>(null);
	const bilan = donnees?.bilan ?? null;
	const choisis = bilan ? encoreLa(bilan, coches) : [];
	const cocher = (cle: string, coche: boolean) => {
		setRefus(null);
		setCoches((avant) => { const suivant = new Set(avant); if (coche) suivant.add(cle); else suivant.delete(cle); return suivant; });
	};
	const jeter = () => {
		setRefus(null);
		agir({ type: 'jeter', fichiers: choisis.map(({ fichier }) => fichier) }).then(
			(fait) => { setJetes(fait); setCoches(new Set()); reessayer(); },
			(cause: unknown) => setRefus(enErreur(cause).message),
		);
	};
	return (
		<Ecran titre={TITRES.menage} outils={<RechercheGlobale />} className="menage">
			<div className="menage-defile defile">
				<div className="recherche-menage">
					<BoutonTravail travail={travail} lancer={() => { setJetes(null); travail.lancer({ type: 'chercher_menage' }); }}>{T.CHERCHER}</BoutonTravail>
					<AvanceeTravail travail={travail} nom={GENRES.menage} />
				</div>
				{jetes !== null && (
					<div className="jetes" role="status">
						{jetes.nombre > 0 && <p>{T.partis(jetes.nombre, jetes.octets)}</p>}
						{jetes.refus.map(({ nom, message }) => <p key={`${nom}${message}`} className="souci">{fr(deuxPoints(nom, message))}</p>)}
					</div>
				)}
				<Zone etat={etat} vide={!donnees} reessayer={reessayer} siVide={null}>
					{bilan && bilan.incompletes.length > 0 && <Bandeau texte={T.pasToutVu(bilan.incompletes)} />}
					{bilan?.tronque && <Bandeau texte={T.TRONQUE} />}
					{bilan
						? <Trouves bilan={bilan} coches={coches} bloquees={bloquees(bilan, coches)} cocher={cocher} />
						: <p className="avant-recherche discret">{fr(T.AVANT)}</p>}
					{donnees && <Restes restes={donnees.restes} />}
				</Zone>
			</div>
			{choisis.length > 0 && <Barre choisis={choisis} jeter={jeter} enCours={enCours} refus={refus} />}
		</Ecran>
	);
}
