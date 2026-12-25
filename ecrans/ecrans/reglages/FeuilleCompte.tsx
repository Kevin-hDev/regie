// La feuille d'un réglage de compte : renoncer ou enregistrer, et un refus qui garde ce qui est écrit.
import { useRef, useState, type ReactNode } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { RENONCER } from '../../textes/composants.ts';
import * as T from '../../textes/comptes.ts';
import { fr } from '../../textes/francais.ts';
import { useComptes } from './useComptes.ts';

type Suite = (comptes: Compte[]) => Compte[];
type Props = { titre: string; bouton?: string; fait?: string; fermer: () => void; children: ReactNode; /** null : une saisie est à reprendre, et elle le dit elle-même. */ lire: () => Suite | null };

export function FeuilleCompte({ titre, bouton = T.ENREGISTRER, fait = T.CHANGES, fermer, children, lire }: Props) {
	const { changer, enCours } = useComptes();
	const [erreur, setErreur] = useState<string | null>(null);
	const parti = useRef(false);
	const renoncer = () => { if (!parti.current) fermer(); };
	const envoyer = async () => {
		const suite = parti.current ? null : lire();
		if (suite === null) return;
		parti.current = true;
		setErreur(null);
		try {
			await changer(fait, suite);
			fermer();
		} catch (cause) {
			setErreur(enErreur(cause).message);
		} finally {
			parti.current = false;
		}
	};
	return (
		<Feuille titre={titre} quandFerme={renoncer}
			actions={<><Bouton onClick={renoncer}>{RENONCER}</Bouton><Bouton genre="fort" enCours={enCours} onClick={() => void envoyer()}>{bouton}</Bouton></>}>
			<div className="feuille-compte" onKeyDown={({ key, target }) => { if (key === 'Enter' && target instanceof HTMLInputElement) void envoyer(); }}>
				{children}
				{erreur && <p className="erreur" role="alert">{fr(erreur)}</p>}
			</div>
		</Feuille>
	);
}
