// La sortie d'une vidéo sur un réseau : où elle en est, son lien, et ce qu'on peut en faire.
import { NomReseau } from '../../../composants/Logo.tsx';
import { CalendarX2, ExternalLink, Pencil } from 'lucide-react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton, BoutonIcone } from '../../../composants/Bouton.tsx';
import { Copier } from '../../../composants/Copier.tsx';
import { etatDe } from '../../../donnees/sorties.ts';
import { MINUTE_MS } from '../../../donnees/useMaintenant.ts';
import { deuxPoints } from '../../../langue/ponctuation.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { Compte } from '../../../plateforme/contrat/Compte.ts';
import type { Releve } from '../../../plateforme/contrat/Releve.ts';
import type { Reseau } from '../../../plateforme/contrat/Reseau.ts';
import type { Sortie } from '../../../plateforme/contrat/Sortie.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { nomReseau } from '../../../textes/controle.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/sorties.ts';
import { MarqueSortie } from '../../sorties/MarqueSortie.tsx';
import { Releves } from './Releves.tsx';

type Props = { reseau: Reseau; compte: Compte | null; sortie?: Sortie; maintenant: number; occupe: boolean; planifier: () => void; constater: () => void; retirer: () => void; noter: (releve: Releve | null) => void };

export function SortieReseau({ reseau, compte, sortie, maintenant, occupe, planifier, constater, retirer, noter }: Props) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const nom = nomReseau(reseau, compte);
	const { prevue_le = null, sortie_le = null, lien = '' } = sortie ?? {};
	const le = sortie_le ?? prevue_le;
	const pour = (geste: string) => fr(deuxPoints(geste, nom));
	if (le === null) {
		return (
			<li data-reseau={reseau} tabIndex={-1} className="sans-sortie">
				<b><NomReseau reseau={reseau} compte={compte} /></b>
				<Bouton onClick={planifier} aria-label={pour(T.PLANIFIER)}>{T.PLANIFIER}</Bouton>
				<Bouton genre="lien" onClick={constater} aria-label={pour(T.DEJA_EN_LIGNE)}>{T.DEJA_EN_LIGNE}</Bouton>
			</li>
		);
	}
	const etat = etatDe({ le, enLigne: sortie_le !== null }, maintenant);
	const oui = etat === 'a_confirmer' ? T.OUI : T.ELLE_EST_EN_LIGNE;
	const ouvrir = () => void plateforme.ouvrirLien(lien).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	return (
		<li data-reseau={reseau} tabIndex={-1} className="une-sortie" data-etat={etat}>
			<b><NomReseau reseau={reseau} compte={compte} /></b>
			<p><MarqueSortie etat={etat} muette />{fr(etat === 'en_ligne' ? T.enLigneLe(le, maintenant) : T.prevueLe(le, maintenant))}</p>
			{etat === 'a_confirmer' && <p className="question">{fr(T.EST_ELLE_EN_LIGNE)}</p>}
			{etat === 'en_ligne' && prevue_le !== null && Math.abs(Date.parse(prevue_le) - Date.parse(le)) >= MINUTE_MS && <p className="discret petit">{fr(T.etaitPrevue(prevue_le, maintenant))}</p>}
			{etat === 'en_ligne' && <p className="discret petit lien-note">{lien === '' ? fr(T.SANS_LIEN) : lien}</p>}
			{etat === 'en_ligne' && <Releves nom={nom} sortie={sortie!} noter={noter} />}
			{/* Un bouton qui change de rôle sous le clavier ferait autre chose au second appui : chaque état a les siens. */}
			<div key={etat} className="boutons">
				{etat === 'en_ligne' ? (
					<>
						{lien !== '' && <Bouton icone={ExternalLink} onClick={ouvrir} aria-label={pour(T.OUVRIR_LIEN)}>{T.OUVRIR_LIEN}</Bouton>}
						{lien !== '' && <Copier texte={lien} nom={T.COPIER_LIEN} quoi={fr(`: ${nom}`)} />}
						<BoutonIcone icone={Pencil} nom={pour(T.CORRIGER)} onClick={constater} />
					</>
				) : (
					<>
						<Bouton genre={etat === 'a_confirmer' ? 'fort' : 'normal'} onClick={constater} aria-label={pour(oui)}>{oui}</Bouton>
						<Bouton onClick={planifier} aria-label={pour(T.DEPLACER)}>{T.DEPLACER}</Bouton>
						<BoutonIcone icone={CalendarX2} nom={pour(T.RETIRER_DU_CALENDRIER)} aria-busy={occupe || undefined} onClick={occupe ? undefined : retirer} />
					</>
				)}
			</div>
		</li>
	);
}
