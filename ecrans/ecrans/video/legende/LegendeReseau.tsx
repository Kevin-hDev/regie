// La légende propre à un réseau. Vide, il reprend la commune : Régie n'a alors rien à garder pour lui.
import { useRef } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Bandeau } from '../../../composants/Zone.tsx';
import { aSonTour } from '../../../donnees/envois.ts';
import { langue } from '../../../langue/dire.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { Fiche } from '../../../plateforme/contrat/Fiche.ts';
import type { Reseau } from '../../../plateforme/contrat/Reseau.ts';
import { RESEAUX, fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/legendes.ts';
import { PAS_ENCORE, REESSAYER_ENREGISTRER } from '../../../textes/scripts.ts';
import { DIT } from '../scripts/Editeur.tsx';
import { useEnregistreur } from '../scripts/useEnregistreur.ts';
import { PiedLegende } from './PiedLegende.tsx';

export function LegendeReseau({ fiche, reseau, credits, sansCommune }: { fiche: Fiche; reseau: Reseau; credits: string[]; sansCommune: boolean }) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const saisie = useRef<HTMLTextAreaElement>(null);
	const { id: video, legendes, revision } = fiche;
	const nom = RESEAUX[reseau];
	const lue = legendes[reseau] ?? '';
	// Aucun chemin de fichier ne commence par « / » : ce nom ne croise jamais celui d'un script. Le texte est sa propre
	// empreinte : une relecture partie avant une écriture se reconnaît, ce que la révision seule ne permet pas.
	const { enregistreur, etat } = useEnregistreur(video, `/legende/${reseau}`, { contenu: lue, empreinte: lue, revision }, async (texte) => {
		await aSonTour(video, () => plateforme.agir({ type: 'ecrire_legende', video, reseau, texte }));
		return { type: 'ecrit', empreinte: texte };
	});
	const { contenu, statut, erreur } = etat;
	const ecrire = (texte: string) => { enregistreur.taper(texte); void enregistreur.vider(); };
	const revenir = () => {
		ecrire('');
		saisie.current?.focus();
		dire(T.REVENUE, { annuler: () => ecrire(contenu) });
	};
	return (
		<div className="editeur">
			<div className="barre-texte">
				<p className="discret petit" role="status">{fr(DIT[statut])}</p>
				{contenu !== '' && <Bouton onClick={revenir}>{T.REVENIR}</Bouton>}
			</div>
			{statut === 'erreur' && <Bandeau texte={erreur ?? PAS_ENCORE} action={<Bouton onClick={() => void enregistreur.vider()}>{REESSAYER_ENREGISTRER}</Bouton>} />}
			{contenu.trim() === '' && <p className="discret">{fr(sansCommune ? `${T.reprendLaCommune(nom)} ${T.SANS_COMMUNE}` : T.reprendLaCommune(nom))}</p>}
			<textarea ref={saisie} className="defile" aria-label={fr(T.contenuDe(nom))} value={contenu} spellCheck lang={langue()} onChange={({ target }) => enregistreur.taper(target.value)} />
			<PiedLegende contenu={contenu} taper={enregistreur.taper} credits={credits} bornee />
		</div>
	);
}
