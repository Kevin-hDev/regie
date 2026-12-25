// Les comptes où sortent les vidéos : leurs réseaux, et ce que le contrôle attend pour chacun.
import { Plus } from 'lucide-react';
import { useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { COMPTES_MAX } from '../../plateforme/contrat/bornes.ts';
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import * as T from '../../textes/comptes.ts';
import { fr } from '../../textes/francais.ts';
import { NouveauCompte } from './NouveauCompte.tsx';
import { UnCompte } from './UnCompte.tsx';

export function Comptes({ comptes }: { comptes: Compte[] }) {
	const dire = useAvis();
	const ajouter = useRef<HTMLButtonElement>(null);
	const [ajoute, setAjoute] = useState(false);
	return (
		<section aria-label={T.COMPTES}>
			<h2>{T.COMPTES}</h2>
			<p className="discret petit">{fr(comptes.length === 0 ? T.AUCUN : T.AIDE)}</p>
			{comptes.length > 0 && <div className="comptes">{comptes.map((compte) => <UnCompte key={compte.id} compte={compte} ajouter={() => ajouter.current} />)}</div>}
			<div className="boutons"><Bouton ref={ajouter} icone={Plus} onClick={() => (comptes.length < COMPTES_MAX ? setAjoute(true) : dire(T.AU_PLUS, { erreur: true }))}>{T.AJOUTER}</Bouton></div>
			{ajoute && <NouveauCompte fermer={() => setAjoute(false)} />}
		</section>
	);
}
