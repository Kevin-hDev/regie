// Le texte ouvert : saisie simple, état d'enregistrement toujours dit, conflit et versions gardées.
import { History } from 'lucide-react';
import { useDeferredValue, useState, type ReactNode } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { Bandeau } from '../../../composants/Zone.tsx';
import { useAvis } from '../../../composants/Avis.tsx';
import { langue } from '../../../langue/dire.ts';
import { virgules } from '../../../langue/ponctuation.ts';
import type { TexteLu } from '../../../plateforme/contrat/TexteLu.ts';
import type { VersionTexte } from '../../../plateforme/contrat/VersionTexte.ts';
import * as T from '../../../textes/scripts.ts';
import { fr } from '../../../textes/francais.ts';
import { jourHeure, poids } from '../../../textes/temps.ts';
import { Conflit } from './Conflit.tsx';
import type { Statut } from './enregistreur.ts';
import { useEnregistreur } from './useEnregistreur.ts';
import { VersionGardee } from './Versions.tsx';

export const DIT: Record<Statut, string> = { enregistre: T.ENREGISTRE, attente: T.PAS_ENCORE, ecriture: T.ENREGISTREMENT, conflit: T.PAS_ENCORE, erreur: T.PAS_ENCORE };

type Props = { video: string; chemin: string; nom: string; lu: TexteLu; /** À la place de la mesure d'un script. taper est null si le texte ne se modifie pas. */ pied?: (contenu: string, taper: ((contenu: string) => void) | null) => ReactNode };

export function Editeur({ video, chemin, nom, lu, pied }: Props) {
	const { enregistreur, etat } = useEnregistreur(video, chemin, lu);
	const [version, setVersion] = useState<VersionTexte | null>(null);
	const dire = useAvis();
	const compte = useDeferredValue(etat.contenu);
	const reprendre = (contenu: string) => {
		const avant = etat.contenu;
		enregistreur.taper(contenu);
		void enregistreur.vider();
		setVersion(null);
		// L'annulation est ici : Régie regroupe les écritures rapprochées, la version d'avant peut ne pas être gardée.
		dire(T.VERSION_REPRISE, { annuler: () => { enregistreur.taper(avant); void enregistreur.vider(); } });
	};
	const versions = lu.versions.map((une) => ({ cle: une.id, texte: virgules([T.versionDu(jourHeure(une.le)), poids(une.octets)]), faire: () => setVersion(une) }));
	return (
		<div className="editeur">
			{!lu.modifiable && <Bandeau texte={T.LECTURE_SEULE} />}
			<div className="barre-texte">
				<p className="discret petit" role="status">{lu.modifiable ? fr(DIT[etat.statut]) : ''}</p>
				<Menu nom={T.VERSIONS} icone={History} sections={[{ titre: versions.length > 0 ? T.VERSIONS : T.AUCUNE_VERSION, entrees: versions }]} />
			</div>
			{etat.statut === 'erreur' && <Bandeau texte={etat.erreur ?? T.PAS_ENCORE} action={<Bouton onClick={() => void enregistreur.vider()}>{T.REESSAYER_ENREGISTRER}</Bouton>} />}
			{etat.disque !== null && <Conflit mienne={etat.contenu} disque={etat.disque.contenu} garder={enregistreur.garderLaMienne} prendre={enregistreur.prendreCelleDuDisque} />}
			{etat.cote !== null && (
				<div className="mise-de-cote">
					<p>{fr(T.MISE_DE_COTE)}</p>
					<Bouton onClick={enregistreur.reprendreLaMienne}>{T.REPRENDRE_LA_MIENNE}</Bouton>
					<Bouton onClick={() => { const garde = etat.cote!; enregistreur.mettreDeCote(null); dire(T.JETEE, { annuler: () => enregistreur.mettreDeCote(garde) }); }}>{T.OUBLIER}</Bouton>
				</div>
			)}
			{version !== null && <VersionGardee video={video} chemin={chemin} version={version} fermer={() => setVersion(null)} reprendre={lu.modifiable && etat.disque === null ? reprendre : null} />}
			{etat.disque === null && (
				<textarea className="defile" aria-label={fr(T.contenuDe(nom))} value={etat.contenu} readOnly={!lu.modifiable} spellCheck lang={langue()} onChange={({ target }) => enregistreur.taper(target.value)} />
			)}
			{pied ? pied(etat.contenu, lu.modifiable && etat.disque === null ? enregistreur.taper : null) : <p className="discret petit">{T.mesure(compte)}</p>}
		</div>
	);
}
