// Le premier lancement, en quatre pas : accueil, ce que contient le dossier, les étapes, puis la préparation. « Je pars de zéro » saute
// le deuxième.
import { useEffect, useRef, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Message } from '../../composants/Zone.tsx';
import { aller } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Modele } from '../../plateforme/contrat/Modele.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { fr } from '../../textes/francais.ts';
import { AUTRE_DOSSIER, CHANGER_EMPLACEMENT, CHOISIR, COMMENCER, CONTINUER, DE_ZERO, EMPLACEMENT, EMPLACEMENT_AIDE, EMPLACEMENT_NEUF, ETAPES_AIDE, ETAPES_TITRE, EXEMPLE, PHRASE, PREPARATION, RETOUR, TROUVE } from '../../textes/lancement.ts';
import { LoaderCircle } from 'lucide-react';
import { AtelierPerdu } from './AtelierPerdu.tsx';
import { ajouterSource, type Source } from './attente.ts';
import { Cartes } from './Cartes.tsx';
import { ExamenSource, useExamen } from './ExamenSource.tsx';
import { MenuLangue } from './MenuLangue.tsx';
import './lancement.css';

function PasDossier({ lieu, depart, retour, autre, continuer }: { lieu: string; depart: Source | null; retour: () => void; autre: () => void; continuer: (source: Source) => void }) {
	const examen = useExamen(lieu, depart?.lieu === lieu ? depart : undefined);
	const { pret, decoupe, ignores, usage } = examen;
	return (
		<>
			<ExamenSource examen={examen} />
			<div className="pied">
				<Bouton onClick={retour}>{RETOUR}</Bouton>
				<Bouton onClick={autre}>{AUTRE_DOSSIER}</Bouton>
				{pret && <Bouton genre="fort" onClick={() => continuer({ lieu, nom: pret.nom, decoupe, ignores, usage })}>{CONTINUER}</Bouton>}
			</div>
		</>
	);
}

export function Lancement() {
	const demarrage = useLecture({ type: 'demarrage' });
	const plateforme = usePlateforme();
	const { agir, enCours } = useAction();
	const [pas, setPas] = useState<1 | 2 | 3 | 4>(1);
	const [lieu, setLieu] = useState<string | null>(null);
	const [source, setSource] = useState<Source | null>(null);
	const [modele, setModele] = useState<Modele>('video_courte');
	const [emplacement, setEmplacement] = useState<string | null>(null);
	const [erreur, setErreur] = useState<string | null>(null);
	const titre = useRef<HTMLHeadingElement>(null);
	const premier = useRef(true);
	// Au clavier et au lecteur d'écran, chaque pas reprend à son titre.
	useEffect(() => {
		if (premier.current) premier.current = false;
		else titre.current?.focus();
	}, [pas]);

	const aller_ = (suivant: 1 | 2 | 3 | 4) => { setErreur(null); setPas(suivant); };
	const tenter = async (geste: () => Promise<void>) => {
		setErreur(null);
		try {
			await geste();
		} catch (cause) {
			setErreur(enErreur(cause).message);
		}
	};
	const choisirSource = () => tenter(async () => {
		const choisi = await plateforme.choisirDossier();
		if (choisi === null) return;
		setLieu(choisi);
		aller_(2);
	});
	const atelier = demarrage.donnees?.atelier_perdu ?? null;
	const ou = emplacement ?? demarrage.donnees?.propose ?? '';
	const commencer = async () => {
		aller_(4);
		// Un dossier de sons ne donne rien à trier.
		aller(source?.usage === 'videos' ? 'videos/a-trier' : '');
		try {
			await agir({ type: 'choisir_atelier', lieu: ou, modele });
		} catch (cause) {
			setPas(3);
			setErreur(enErreur(cause).message);
			return;
		}
		if (source) await ajouterSource(plateforme, source);
	};

	return (
		<>
			{/* Au premier pas seulement : la page se relit en changeant de langue, et les choix des pas suivants seraient à refaire. */}
			<header className="outils" data-tauri-drag-region>{pas === 1 && demarrage.donnees && atelier === null && <MenuLangue />}</header>
			<main className="defile lancement" tabIndex={-1} aria-label={TITRES.lancement}>
				{atelier !== null ? <AtelierPerdu lieu={atelier} reessayer={demarrage.reessayer} /> : (
					<div className="pas" data-pas={pas}>
						<h1 ref={titre} tabIndex={-1}>{fr(pas === 1 ? TITRES.lancement : pas === 2 ? TROUVE : pas === 3 ? ETAPES_TITRE : PREPARATION)}</h1>
						{erreur && <p className="erreur" role="alert">{fr(erreur)}</p>}
						{pas === 1 && (
							<>
								<p className="discret">{fr(PHRASE)}</p>
								<div className="pied">
									<Bouton enCours={enCours} onClick={() => tenter(async () => { await agir({ type: 'essayer_exemple' }); aller(''); })}>{EXEMPLE}</Bouton>
									<Bouton onClick={() => { setSource(null); aller_(3); }}>{DE_ZERO}</Bouton>
									<Bouton genre="fort" onClick={choisirSource}>{CHOISIR}</Bouton>
								</div>
							</>
						)}
						{pas === 2 && lieu !== null && <PasDossier key={lieu} lieu={lieu} depart={source} retour={() => aller_(1)} autre={choisirSource} continuer={(choisie) => { setSource(choisie); aller_(3); }} />}
						{pas === 3 && (
							<>
								<p className="discret">{fr(ETAPES_AIDE)}</p>
								<Cartes nom={ETAPES_TITRE} valeur={modele} quand={setModele} choix={(demarrage.donnees?.modeles ?? []).map((un) => ({ valeur: un.modele, titre: un.liste.nom, detail: un.liste.etapes.map(({ nom }) => nom).join(' → ') }))} />
								<div className="emplacement">
									<h2>{fr(EMPLACEMENT)}</h2>
									<p className="chemin">{ou}</p>
									<p className="discret petit">{fr(source ? EMPLACEMENT_AIDE : EMPLACEMENT_NEUF)}</p>
									<Bouton genre="lien" onClick={() => tenter(async () => { const choisi = await plateforme.choisirDossier(); if (choisi !== null) setEmplacement(choisi); })}>{CHANGER_EMPLACEMENT}</Bouton>
								</div>
								<div className="pied">
									<Bouton onClick={() => aller_(source ? 2 : 1)}>{RETOUR}</Bouton>
									<Bouton genre="fort" onClick={commencer}>{COMMENCER}</Bouton>
								</div>
							</>
						)}
						{pas === 4 && <Message icone={LoaderCircle} tourne texte={PREPARATION} />}
					</div>
				)}
			</main>
		</>
	);
}
