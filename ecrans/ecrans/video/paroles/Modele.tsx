// Le modèle qui écoute : ce que c'est, où il en est, et ce qu'on peut en faire. Le même dans le volet Paroles et dans les Réglages.
import { Download, ExternalLink } from 'lucide-react';
import { useRef } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import { useRelais } from '../../../composants/clavier.ts';
import { Etat } from '../../../composants/Etat.tsx';
import { AvanceeTravail, BoutonTravail } from '../../../composants/SuiviTravail.tsx';
import { useAction } from '../../../donnees/useAction.ts';
import { useTravail } from '../../../donnees/useTravail.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { OutilEcoute } from '../../../plateforme/contrat/OutilEcoute.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/paroles.ts';
import { poids } from '../../../textes/temps.ts';
import './paroles.css';

export function Modele({ outil: { telechargeable, modele } }: { outil: OutilEcoute }) {
	const { nom, source, etat } = modele;
	const plateforme = usePlateforme();
	const dire = useAvis();
	const { agir, enCours } = useAction();
	const travail = useTravail('telechargement', null);
	const zone = useRef<HTMLDivElement>(null);
	const relais = useRelais(zone);
	/** Un seul dialogue à la fois : le second appui en ouvrirait un autre. */
	const choisit = useRef(false);
	const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	const choisir = async () => {
		if (choisit.current) return;
		choisit.current = true;
		try {
			const [lieu] = await plateforme.choisirFichiers('autre');
			if (lieu !== undefined) travail.lancer({ type: 'choisir_modele', lieu });
		} catch (cause) {
			signaler(cause);
		} finally {
			choisit.current = false;
		}
	};
	const effacer = () => { agir({ type: 'effacer_modele' }).then(() => dire(pret ? T.MODELE_EFFACE : T.COMMENCE_EFFACE), signaler); };
	const taille = poids(modele.octets);
	const pret = etat.type === 'pret';
	return (
		<div ref={zone} className="modele" {...relais}>
			<p>{fr(T.ceQuEstLeModele(taille))}</p>
			{!pret && !telechargeable && <p>{fr(T.modeleAChoisir(nom))}</p>}
			{pret && !travail.enRoute ? <Etat genre="fait" texte={T.MODELE_PRET} /> : <AvanceeTravail travail={travail} nom={T.INSTALLATION} />}
			{!pret && !travail.enRoute && <Etat genre="manque" texte={etat.type === 'commence' ? T.modeleCommence(poids(etat.octets), taille) : T.MODELE_ABSENT} />}
			<div className="boutons">
				{(travail.enRoute || (!pret && telechargeable)) && (
					<BoutonTravail travail={travail} icone={Download} lancer={() => travail.lancer({ type: 'telecharger_modele' })}>{etat.type === 'commence' ? T.REPRENDRE : `${T.TELECHARGER} (${taille})`}</BoutonTravail>
				)}
				{!travail.enRoute && (pret ? <Bouton enCours={enCours} onClick={effacer}>{T.EFFACER_MODELE}</Bouton> : <Bouton onClick={() => void choisir()}>{T.CHOISIR_MODELE}</Bouton>)}
				{!travail.enRoute && etat.type === 'commence' && <Bouton enCours={enCours} onClick={effacer}>{T.EFFACER_COMMENCE}</Bouton>}
			</div>
			{pret && !travail.enRoute && <p className="discret petit">{fr(T.effacerLibere(taille))}</p>}
			<div className="origine discret petit">
				<span>{fr(T.licence(modele.licence))}</span>
				<Bouton genre="lien" icone={ExternalLink} onClick={() => void plateforme.ouvrirLien(source).catch(signaler)}>{T.PAGE_DU_MODELE}</Bouton>
			</div>
		</div>
	);
}
