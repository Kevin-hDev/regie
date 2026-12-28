import { Trash2 } from 'lucide-react';
import { useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Deplier } from '../../composants/Deplier.tsx';
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { Logo, NomsReseaux } from '../../composants/Logo.tsx';
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/comptes.ts';
import { nomReseau } from '../../textes/controle.ts';
import { RESEAUX, fr } from '../../textes/francais.ts';
import { basculerReseau, changerCompte } from './modifierComptes.ts';
import { HeureHabituelle } from './HeureHabituelle.tsx';
import { ReglerReseau } from './ReglerReseau.tsx';
import { ReglerSon } from './ReglerSon.tsx';
import { Saisie } from './Saisie.tsx';
import { useComptes } from './useComptes.ts';

export function UnCompte({ compte, ajouter }: { compte: Compte; /** Où va le clavier quand le dernier s'en va. */ ajouter: () => HTMLElement | null }) {
	const { changer } = useComptes();
	const dire = useAvis();
	const [ouvert, setOuvert] = useState(false);
	const [regle, setRegle] = useState<Reseau | 'son' | null>(null);
	// Après un refus, le nom reprend ce que Régie a gardé.
	const [refus, setRefus] = useState(0);
	const faire = (texte: string, suite: (comptes: Compte[]) => Compte[], ensuite?: () => void) =>
		void changer(texte, suite).then(ensuite, (cause: unknown) => { dire(enErreur(cause).message, { erreur: true }); setRefus((avant) => avant + 1); });
	const modifier = (change: (actuel: Compte) => Compte) => faire(T.CHANGES, (comptes) => changerCompte(comptes, compte.id, change));
	const retirer = (ligne: Element) => faire(T.RETIRE, (comptes) => comptes.filter(({ id }) => id !== compte.id), garderClavier(ligne, [...chezLesVoisines(ligne, '.deplier'), ajouter()]));
	const reseaux = (Object.keys(RESEAUX) as Reseau[]).filter((reseau) => compte.reseaux[reseau]);
	return (
		<div className="liste-etapes" role="group" aria-label={fr(compte.nom)}>
			<div className="liste-tete">
				<Deplier nom={compte.nom} ouvert={ouvert} quand={setOuvert}>{!ouvert && (reseaux.length > 0 ? <NomsReseaux reseaux={reseaux} compte={compte} /> : T.AUCUN_RESEAU)}</Deplier>
				<BoutonIcone icone={Trash2} nom={T.retirer(compte.nom)} onClick={({ currentTarget }) => retirer(currentTarget.closest('.liste-etapes')!)} />
			</div>
			{ouvert && <ul className="rangees reglages-compte">
				<li><p aria-hidden>{T.NOM}</p><Saisie nom={T.NOM} valeur={compte.nom} refus={refus} quand={(nom) => modifier((actuel) => ({ ...actuel, nom }))} /></li>
				<HeureHabituelle heure={compte.heure} refus={refus} quand={(heure) => modifier((actuel) => ({ ...actuel, heure }))} />
				{(Object.keys(RESEAUX) as Reseau[]).map((reseau) => {
					const limites = compte.reseaux[reseau];
					const nom = nomReseau(reseau, compte);
					return (
						<li key={reseau}>
							<Interrupteur avant={<Logo de={reseau} />} nom={nom} valeur={limites !== undefined} quand={(oui) => modifier((actuel) => basculerReseau(actuel, reseau, oui))} />
							{limites && <><p className="discret petit">{fr(T.resume(limites))}</p><Bouton genre="lien" aria-label={fr(T.regler(nom))} onClick={() => setRegle(reseau)}>{T.REGLER}</Bouton></>}
						</li>
					);
				})}
				<li>
					<p>{T.SON_ET_IMAGES}</p>
					<p className="discret petit">{fr(T.resumeSon(compte))}</p>
					<Bouton genre="lien" aria-label={fr(T.regler(T.SON_ET_IMAGES.toLowerCase()))} onClick={() => setRegle('son')}>{T.REGLER}</Bouton>
				</li>
			</ul>}
			{regle === 'son' && <ReglerSon compte={compte} fermer={() => setRegle(null)} />}
			{regle !== null && regle !== 'son' && compte.reseaux[regle] && <ReglerReseau compte={compte} reseau={regle} fermer={() => setRegle(null)} />}
		</div>
	);
}
