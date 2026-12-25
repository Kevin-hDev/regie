// Le volume voulu pour un compte, et à partir de quand une image arrêtée se signale.
import { useState } from 'react';
import { Curseur } from '../../composants/Curseur.tsx';
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { CRETE_MIN_DB, FIGE_MAX_S, FIGE_MIN_S, LUFS_ECART_MAX, LUFS_ECART_MIN, LUFS_MAX, LUFS_MIN } from '../../plateforme/contrat/bornes.ts';
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import * as T from '../../textes/comptes.ts';
import { UNITES } from '../../textes/controle.ts';
import { fr } from '../../textes/francais.ts';
import { SEUIL_DEPART_S } from '../erreurs/seuil.ts';
import { FeuilleCompte } from './FeuilleCompte.tsx';
import { changerCompte } from './modifierComptes.ts';

export function ReglerSon({ compte, fermer }: { compte: Compte; fermer: () => void }) {
	const [son, setSon] = useState(compte.son);
	const [signale, setSignale] = useState(compte.fige_s !== null);
	const [seuil, setSeuil] = useState(compte.fige_s ?? SEUIL_DEPART_S);
	const lire = () => (comptes: Compte[]) => changerCompte(comptes, compte.id, (actuel) => ({ ...actuel, son, fige_s: signale ? seuil : null }));
	return (
		<FeuilleCompte titre={T.SON_ET_IMAGES} fermer={fermer} lire={lire}>
			<Curseur nom={T.NIVEAU} valeur={son.lufs} min={LUFS_MIN} max={LUFS_MAX} pas={0.5} texte={T.lufs(son.lufs)} quand={(lufs) => setSon((avant) => ({ ...avant, lufs }))} />
			<Curseur nom={T.ECART} valeur={son.ecart} min={LUFS_ECART_MIN} max={LUFS_ECART_MAX} pas={0.5} texte={T.aPres(son.ecart)} quand={(ecart) => setSon((avant) => ({ ...avant, ecart }))} />
			<Curseur nom={T.CRETE} valeur={son.crete_max_db} min={CRETE_MIN_DB} max={0} pas={0.5} texte={T.dbtp(son.crete_max_db)} quand={(crete_max_db) => setSon((avant) => ({ ...avant, crete_max_db }))} />
			<p className="discret petit">{fr(UNITES)}</p>
			<Interrupteur nom={T.SIGNALER} valeur={signale} quand={setSignale} />
			{signale && <Curseur nom={T.SEUIL} valeur={seuil} min={FIGE_MIN_S} max={FIGE_MAX_S} pas={0.1} texte={T.secondes(seuil)} quand={setSeuil} />}
		</FeuilleCompte>
	);
}
