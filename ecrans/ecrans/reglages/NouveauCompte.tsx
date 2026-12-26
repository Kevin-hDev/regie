import { Logo } from '../../composants/Logo.tsx';
import { useState } from 'react';
import { Capsule } from '../../composants/Capsule.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import { COMPTES_TYPES } from '../../plateforme/contrat/reseaux.ts';
import * as T from '../../textes/comptes.ts';
import { RESEAUX, fr } from '../../textes/francais.ts';
import { FeuilleCompte } from './FeuilleCompte.tsx';
import { nouveauCompte } from './modifierComptes.ts';

type Genre = keyof typeof T.MODELES;

export function NouveauCompte({ fermer }: { fermer: () => void }) {
	const [nom, setNom] = useState('');
	const [erreur, setErreur] = useState<string | null>(null);
	const [genre, setGenre] = useState<Genre>('video_courte');
	const [coches, setCoches] = useState<Reseau[]>([]);
	const type = COMPTES_TYPES.find(({ modele }) => modele === genre)!;
	const lire = () => {
		if (nom.trim() === '') { setErreur(T.NOM_VIDE); return null; }
		const compte = nouveauCompte(crypto.randomUUID(), nom.trim(), type, coches);
		return (comptes: Compte[]) => [...comptes, compte];
	};
	return (
		<FeuilleCompte titre={T.AJOUTER} bouton={T.AJOUTER_CE_COMPTE} fait={T.AJOUTE} fermer={fermer} lire={lire}>
			<Champ nom={T.NOM} valeur={nom} quand={(ecrit) => { setNom(ecrit); setErreur(null); }} max={NOM_CARACTERES} exemple={T.NOM_EXEMPLE} erreur={erreur} focus />
			<div className="genre-compte">
				<p className="discret petit" aria-hidden>{T.GENRE}</p>
				<Capsule nom={T.GENRE} valeur={genre} quand={setGenre} pleine choix={(Object.keys(T.MODELES) as Genre[]).map((cle) => ({ valeur: cle, texte: T.MODELES[cle] }))} />
			</div>
			<div className="genre-compte" role="group" aria-label={T.RESEAUX_DU_COMPTE}>
				<p className="discret petit">{fr(T.SANS_RESEAU)}</p>
				{(Object.keys(RESEAUX) as Reseau[]).map((reseau) => <Interrupteur key={reseau} avant={<Logo de={reseau} />} nom={RESEAUX[reseau]} valeur={coches.includes(reseau)} quand={(oui) => setCoches((avant) => (oui ? [...avant, reseau] : avant.filter((un) => un !== reseau)))} />)}
			</div>
		</FeuilleCompte>
	);
}
