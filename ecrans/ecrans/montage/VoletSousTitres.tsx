// Les sous-titres du montage : les demander, les lire en choisissant leur instant, les corriger à leur place, choisir leur style.
import { Captions, LoaderCircle, Pencil, RefreshCw, SlidersHorizontal, Trash2, TriangleAlert } from 'lucide-react';
import { useEffect, useId, useRef, useState, type KeyboardEvent } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { Capsule } from '../../composants/Capsule.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { AvanceeTravail, BoutonTravail } from '../../composants/SuiviTravail.tsx';
import { Message } from '../../composants/Zone.tsx';
import { phrasesVues, type PhraseVue } from '../../montage/sousTitres.ts';
import { SOUS_TITRE_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/montageDessus.ts';
import { PHRASES, REGLER_LE_STYLE, STYLES } from '../../textes/stylesPrets.ts';
import { horloge } from '../../textes/temps.ts';
import { useEcriture } from './dessus/ecrireSousTitres.ts';
import { corriger } from './dessus/reglerDessus.ts';
import { idPhrase } from './pistes/gestesDessus.ts';
import { StylesDeSousTitres } from './styles/StylesDeSousTitres.tsx';
import type { EtatMontage } from './useMontage.ts';
import './voletSousTitres.css';

const texteDe = ({ mots }: PhraseVue) => mots.map(({ texte }) => texte).join(' ');
/** Au-delà, la liste se coupe : un montage de deux heures en a des milliers. */
const MONTREES_MAX = 500;

/** Une phrase entendue en plusieurs morceaux a autant de lignes : la sienne, et la combientième. */
type Ligne = { id: string; morceau: number };

type Props = { montage: EtatMontage; allerA: (t: number) => void; /** Montre les réglages de la phrase choisie. */ choisirStyle: () => void };

export function VoletSousTitres({ montage, allerA, choisirStyle }: Props) {
	const { vu: { montage: ecrit, lecture_seule: fige }, choisi, choisir } = montage;
	const travail = useEcriture(ecrit.video);
	const phrases = phrasesVues(ecrit);
	const [demande, demander] = useState(false);
	const zone = useId();
	const [onglet, ouvrir] = useState<'phrases' | 'styles'>('phrases');
	/** `texte` : null tant que rien n'est tapé. */
	const [corrige, setCorrige] = useState<Ligne & { texte: string | null } | null>(null);
	const panneau = useRef<HTMLDivElement>(null);
	/** Le rang de la ligne qui avait le clavier : elle le reprend, ou, retirée, celle qui a pris sa place. */
	const aRendre = useRef<number | null>(null);
	useEffect(() => {
		if (aRendre.current === null || corrige !== null) return;
		const lignes = panneau.current!.querySelectorAll<HTMLButtonElement>('.phrase-montage');
		if (document.activeElement === document.body) (lignes[Math.min(aRendre.current, lignes.length - 1)] ?? panneau.current!.querySelector('button'))?.focus();
		aRendre.current = null;
	});

	const corrigees = ecrit.sous_titres.medias.some((media) => media.phrases.some(({ corrigee }) => corrigee));
	const refaire = () => (corrigees ? demander(true) : travail.ecrire(false));
	const lancer = (garder: boolean) => { demander(false); travail.ecrire(garder); };
	const ligne = (phrase: PhraseVue): Ligne => ({ id: idPhrase(phrase), morceau: phrases.filter((une) => idPhrase(une) === idPhrase(phrase)).indexOf(phrase) });
	const aller = (phrase: PhraseVue) => { allerA(phrase.debut_s); choisir(idPhrase(phrase)); };
	const fermer = (phrase: PhraseVue) => { aRendre.current = phrases.indexOf(phrase); setCorrige(null); };
	const enregistrer = (phrase: PhraseVue) => {
		if (corrige !== null && corrige.texte !== null) montage.faire('sous_titres', corriger(phrase.media, phrase.id, corrige.morceau, corrige.texte)(montage.actuel().montage) as never);
		fermer(phrase);
	};
	const retirer = (phrase: PhraseVue) => {
		aRendre.current = phrases.indexOf(phrase);
		montage.faire('retirer', [{ quoi: 'retirer_phrase', media: phrase.media, id: phrase.id }]);
	};
	const surTouche = (evenement: KeyboardEvent, phrase: PhraseVue) => {
		if (evenement.nativeEvent.isComposing) return;
		const faire = { Enter: () => enregistrer(phrase), Escape: () => fermer(phrase) }[evenement.key];
		if (faire === undefined) return;
		evenement.preventDefault();
		evenement.stopPropagation();
		faire();
	};

	if (phrases.length === 0) {
		if (travail.enRoute) return <div ref={panneau} className="panneau"><Message icone={LoaderCircle} tourne texte={T.ECRITURE} action={<><AvanceeTravail travail={travail} nom={T.ECRITURE} /><BoutonTravail travail={travail} lancer={() => travail.ecrire(false)}>{T.ECRIRE}</BoutonTravail></>} /></div>;
		const bouton = !fige && <BoutonTravail travail={travail} lancer={() => travail.ecrire(false)} icone={Captions}>{T.ECRIRE}</BoutonTravail>;
		return <div ref={panneau} className="panneau"><Message icone={travail.erreur === null ? Captions : TriangleAlert} texte={travail.erreur ?? T.EXPLICATION} action={bouton} /></div>;
	}
	const premiere = phrases.find((phrase) => idPhrase(phrase) === choisi) ?? phrases[0];
	return (
		<div ref={panneau} className="panneau">
			<div className="tete-volet">
				<p className="petit discret pousse">{fr(T.ECRITS_VOIX)}</p>
				{!fige && !travail.enRoute && <BoutonIcone icone={RefreshCw} nom={T.REFAIRE} onClick={refaire} />}
			</div>
			<AvanceeTravail travail={travail} nom={T.ECRITURE} />
			{travail.enRoute && <BoutonTravail travail={travail} lancer={refaire}>{T.REFAIRE}</BoutonTravail>}
			<Capsule nom={T.SOUS_TITRES} choix={[{ valeur: 'phrases', texte: PHRASES }, { valeur: 'styles', texte: STYLES }]} valeur={onglet} quand={ouvrir} onglets={zone} pleine />
			<div id={zone} role="tabpanel" className="defile">
				{onglet === 'styles' ? <StylesDeSousTitres montage={montage} /> : <ul className="phrases-montage" aria-label={fr(T.LISTE)}>
					{phrases.slice(0, MONTREES_MAX).map((phrase) => {
						const [id, texte] = [idPhrase(phrase), texteDe(phrase)];
						const cle = `${id} ${phrase.debut_s}`;
						if (corrige?.id === id && corrige.morceau === ligne(phrase).morceau) {
							return <li key={cle}><Champ nom={T.PHRASE_A_CORRIGER} valeur={corrige.texte ?? texte} lignes={3} max={SOUS_TITRE_CARACTERES} focus aide={T.RELIRE} quand={(suite) => setCorrige({ ...corrige, texte: suite })} auClavier={(evenement) => surTouche(evenement, phrase)} quandQuitte={() => enregistrer(phrase)} /></li>;
						}
						return (
							<li key={cle} data-choisi={choisi === id || undefined}>
								<button type="button" className="phrase-montage" aria-current={choisi === id || undefined} onClick={() => aller(phrase)}>
									<span className="instant">{horloge(phrase.debut_s)}</span><span>{texte}</span>
								</button>
								{!fige && (
									<span className="actions">
										<BoutonIcone icone={Pencil} nom={T.corrigerCette(texte)} onClick={() => setCorrige({ ...ligne(phrase), texte: null })} />
										<BoutonIcone icone={Trash2} nom={T.retirerCette(texte)} onClick={() => retirer(phrase)} />
									</span>
								)}
							</li>
						);
					})}
				</ul>}
			</div>
			{onglet === 'styles' && <Bouton icone={SlidersHorizontal} onClick={() => { choisir(idPhrase(premiere)); choisirStyle(); }}>{REGLER_LE_STYLE}</Bouton>}
			{demande && (
				<Feuille titre={T.REFAIRE} quandFerme={() => demander(false)} actions={<><Bouton onClick={() => lancer(false)}>{T.TOUT_REFAIRE}</Bouton><Bouton genre="fort" autoFocus onClick={() => lancer(true)}>{T.GARDER}</Bouton></>}>
					<p>{fr(T.CORRIGEES)}</p>
				</Feuille>
			)}
		</div>
	);
}
