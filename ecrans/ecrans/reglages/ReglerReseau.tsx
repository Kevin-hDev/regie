// Ce que le contrôle attend sur un réseau, et d'où viennent les valeurs proposées.
import { ExternalLink } from 'lucide-react';
import { useState } from 'react';
import { ditDuMoteur } from '../../langue/dire.ts';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import { RESEAUX } from '../../plateforme/contrat/reseaux.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/comptes.ts';
import { nomReseau } from '../../textes/controle.ts';
import { fr } from '../../textes/francais.ts';
import { FeuilleCompte } from './FeuilleCompte.tsx';
import { changerCompte, lireLimites, saisiesDe, type Saisies } from './modifierComptes.ts';

const CHAMPS: { cle: keyof Saisies; nom: string }[] = [{ cle: 'largeur', nom: T.LARGEUR }, { cle: 'hauteur', nom: T.HAUTEUR }, { cle: 'min', nom: T.DUREE_MIN }, { cle: 'max', nom: T.DUREE_MAX }, { cle: 'legende', nom: T.LEGENDE_MAX }];

export function ReglerReseau({ compte, reseau, fermer }: { compte: Compte; reseau: Reseau; fermer: () => void }) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const [autre, setAutre] = useState(compte.autre);
	const [saisies, setSaisies] = useState(() => saisiesDe(compte.reseaux[reseau]!));
	const [faux, setFaux] = useState<{ champ: keyof Saisies; erreur: string } | null>(null);
	const connu = RESEAUX.find((un) => un.reseau === reseau);
	const lire = () => {
		const lu = lireLimites(saisies);
		if ('champ' in lu) { setFaux(lu); return null; }
		return (comptes: Compte[]) => changerCompte(comptes, compte.id, (actuel) => ({ ...actuel, autre: reseau === 'autre' ? autre.trim() : actuel.autre, reseaux: { ...actuel.reseaux, [reseau]: lu.limites } }));
	};
	const ouvrir = (lien: string) => void plateforme.ouvrirLien(lien).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	return (
		<FeuilleCompte titre={nomReseau(reseau, compte)} fermer={fermer} lire={lire}>
			{reseau === 'autre' && <Champ nom={T.NOM_AUTRE} valeur={autre} quand={setAutre} max={NOM_CARACTERES} />}
			<div className="limites">
				{CHAMPS.map(({ cle, nom }, rang) => <Champ key={cle} nom={nom} valeur={saisies[cle]} quand={(ecrit) => { setSaisies((avant) => ({ ...avant, [cle]: ecrit })); setFaux(null); }} max={12} erreur={faux?.champ === cle ? faux.erreur : null} focus={rang === 0 && reseau !== 'autre'} />)}
			</div>
			<p className="discret petit">{fr(T.VIDE_SANS_CONTROLE)}</p>
			{connu?.source && connu.lu_le
				? <p className="discret petit">{fr(T.source(connu.lu_le))} <Bouton genre="lien" icone={ExternalLink} onClick={() => ouvrir(connu.source)}>{new URL(connu.source).hostname}</Bouton></p>
				: <p className="discret petit">{fr(T.SANS_SOURCE)}</p>}
			{connu?.reserve && <p className="discret petit texte-libre">{fr(ditDuMoteur(connu.reserve))}</p>}
		</FeuilleCompte>
	);
}
