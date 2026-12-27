// Les doublons et les gros fichiers oubliés : une ligne par fichier, avec sa case, ou la raison pour laquelle il n'en a pas.
import { useId, type ReactNode } from 'react';
import { Case } from '../../composants/Case.tsx';
import { virgules } from '../../langue/ponctuation.ts';
import type { BilanMenage } from '../../plateforme/contrat/BilanMenage.ts';
import type { FichierTrouve } from '../../plateforme/contrat/FichierTrouve.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/menage.ts';
import { jour, poids } from '../../textes/temps.ts';
import { cleDeFichier } from './selection.ts';

export type Coches = { coches: ReadonlySet<string>; bloquees: ReadonlySet<string>; cocher: (cle: string, coche: boolean) => void };

function Ligne({ fichier, taille, coches, bloquees, cocher }: { fichier: FichierTrouve; /** Le poids, quand le titre du groupe ne le dit pas. */ taille?: boolean } & Coches) {
	const raison = useId();
	const cle = cleDeFichier(fichier);
	const bloquee = bloquees.has(cle);
	return (
		<li>
			{fichier.utilise_par === null
				? <Case nom={T.caseDe(fichier.nom, fichier.place)} coche={coches.has(cle)} bloquee={bloquee} decrite={bloquee ? raison : undefined} quand={(coche) => cocher(cle, coche)} />
				: <span className="sans-case" />}
			<div>
				<p className="coupe">{fichier.nom}</p>
				<p className="discret petit">{fr(virgules([fichier.place, taille && poids(fichier.octets), T.modifieLe(jour(fichier.modifie_le))]))}</p>
				{fichier.utilise_par !== null && <p className="discret petit">{T.gardeParVideo(fichier.utilise_par)}</p>}
				{bloquee && <p id={raison} className="souci petit">{T.IL_EN_FAUT_UN}</p>}
			</div>
		</li>
	);
}

const Partie = ({ titre, regle, children }: { titre: string; regle?: string; children: ReactNode }) => {
	const id = useId();
	return (
		<section className="partie-menage" aria-labelledby={id}>
			<h2 id={id}>{titre}</h2>
			{regle && <p className="discret petit">{regle}</p>}
			{children}
		</section>
	);
};

export function Trouves({ bilan, ...choix }: { bilan: BilanMenage } & Coches) {
	return (
		<>
			<Partie titre={T.DOUBLONS}>
				{bilan.doublons.length === 0 && <p className="discret">{T.AUCUN_DOUBLON}</p>}
				{bilan.doublons.map(({ octets, exemplaires }) => (
					<div key={cleDeFichier(exemplaires[0])} className="groupe-doublon" role="group" aria-label={T.identiques(exemplaires.length, octets)}>
						<h3>{T.identiques(exemplaires.length, octets)}</h3>
						<ul>{exemplaires.map((un) => <Ligne key={cleDeFichier(un)} fichier={un} {...choix} />)}</ul>
					</div>
				))}
			</Partie>
			<Partie titre={T.OUBLIES} regle={T.OUBLIES_REGLE}>
				{bilan.oublies.length === 0
					? <p className="discret">{T.AUCUN_OUBLIE}</p>
					: <ul>{bilan.oublies.map((un) => <Ligne key={cleDeFichier(un)} fichier={un} taille {...choix} />)}</ul>}
			</Partie>
		</>
	);
}
