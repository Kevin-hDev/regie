// La feuille « Exporter » : ce que sera le fichier, vidéo ou son seul, ce qui y manquera, et le bouton qui le fait.
import { useQueryClient } from '@tanstack/react-query';
import { TriangleAlert, Upload } from 'lucide-react';
import { useEffect, useRef, useState, type CSSProperties } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Capsule } from '../../../composants/Capsule.tsx';
import { Champ } from '../../../composants/Champ.tsx';
import { Feuille } from '../../../composants/Feuille.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { useAction } from '../../../donnees/useAction.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import { useLecteurMontage } from '../../../montage/useLecteurMontage.ts';
import { useAdressesPolices } from '../usePolices.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import { NOM_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import type { MontageVu } from '../../../plateforme/contrat/MontageVu.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { RENONCER } from '../../../textes/composants.ts';
import * as T from '../../../textes/exportMontage.ts';
import { fr } from '../../../textes/francais.ts';
import { CADENCE } from '../../../textes/reglagesMontage.ts';
import { useClassement } from '../../videos/classement.ts';
import { choixDe, exporter, fermerExport, noterChoix, type Choix } from './demande.ts';
import { DossierExport } from './DossierExport.tsx';
import { estimer, poidsDuSon } from './estimer.ts';
import { nomDuFichier } from './nomDuFichier.ts';
import { avertissements, empechement } from './prevenir.ts';
import './feuilleExporter.css';

const CADENCES_PROPOSEES = [24, 30, 60];

function Reglage<Valeur extends string>({ nom, textes, valeur, quand }: { nom: string; textes: Record<Valeur, string>; valeur: Valeur; quand: (valeur: Valeur) => void }) {
	const choix = (Object.keys(textes) as Valeur[]).map((une) => ({ valeur: une, texte: textes[une] }));
	return <div className="champ"><p className="discret" aria-hidden>{fr(nom)}</p><Capsule nom={nom} choix={choix} valeur={valeur} quand={quand} pleine /></div>;
}

/** `instant` : l'image montrée, celle que la personne regardait. */
export function FeuilleExporter({ vu, titre, instant }: { vu: MontageVu; titre: string; instant: number }) {
	const { montage } = vu;
	const { video, format: { images_par_s } } = montage;
	const plateforme = usePlateforme();
	const client = useQueryClient();
	const { agir } = useAction();
	const dire = useAvis();
	const [choix, setChoix] = useState(() => choixDe(video));
	const [part, setPart] = useState(false);
	const [refus, setRefus] = useState<string | null>(null);
	const ouverte = useRef(false);
	const renonce = useRef(false);
	useEffect(() => { ouverte.current = true; return () => { ouverte.current = false; }; }, []);
	const apercu = useLecteurMontage(vu, (media) => plateforme.media(media), useAdressesPolices());
	useEffect(() => apercu.aller(instant), []);

	const videos = useLecture({ type: 'videos' }).donnees ?? [];
	const listes = useLecture({ type: 'demarrage' }).donnees?.atelier?.fiche.listes ?? [];
	const fichiers = useLecture({ type: 'video', video }).donnees?.fichiers ?? [];
	const { classer } = useClassement(videos, listes);
	const etape = listes[0]?.etapes[0];
	const aRanger = etape !== undefined && videos.some(({ id, etape: { type } }) => id === video && type === 'a_trier');

	const nom = choix.nom ?? titre;
	const son = choix.format === 'video' ? null : choix.format;
	const fichier = nomDuFichier(nom, choix.format);
	const deja = fichiers.some((un) => un.nom.toLowerCase() === fichier.toLowerCase());
	const cadences = [...new Set([...CADENCES_PROPOSEES, images_par_s])].sort((a, b) => a - b);
	const imagesParS = choix.imagesParS !== null && cadences.includes(choix.imagesParS) ? choix.imagesParS : images_par_s;
	const { largeur, hauteur, octets: octetsVideo } = estimer(montage, apercu.dureeS, { ...choix, imagesParS });
	const octets = son === null ? octetsVideo : poidsDuSon(son, apercu.dureeS);
	const empeche = empechement(vu, son !== null);
	const sousTitres = montage.sous_titres.medias.some(({ phrases }) => phrases.length > 0);
	const eteint = part || empeche !== null || nom.trim() === '';
	const souci = empeche ?? refus;

	// Un refus d'avant ne dit plus rien de ce qu'on vient de régler.
	const changer = (neuf: Partial<Choix>) => { const voulu = { ...choix, ...neuf }; setChoix(voulu); noterChoix(video, voulu); setRefus(null); };
	const fermer = () => { renonce.current = true; fermerExport(video); };
	const envoyer = async () => {
		if (eteint) return;
		setPart(true);
		setRefus(null);
		try {
			const demande = { type: 'exporter_montage' as const, video, nom: nom.trim(), taille: choix.taille, images_par_s: imagesParS, qualite: choix.qualite, srt: son === null && sousTitres && choix.srt, ...(son !== null && { format: son }), ...(choix.dossier !== null && { dossier: choix.dossier }) };
			const { id } = await exporter(agir, client, demande);
			if (renonce.current) return void await agir({ type: 'arreter_travail', travail: id });
			fermerExport(video);
			// Un son ne finit pas la vidéo : elle reste à trier.
			if (son === null && aRanger && choix.ranger) await classer([video], { type: 'en_cours', liste: listes[0].id, etape: etape.id });
		} catch (cause) {
			const { message } = enErreur(cause);
			if (ouverte.current) setRefus(message); else dire(message, { erreur: true });
		}
		setPart(false);
	};

	return (
		<Feuille titre={T.EXPORTER} quandFerme={fermer} large valider={() => void envoyer()} actions={(
			<div className="pied-export">
				{souci !== null && <p className="souci" role="alert">{fr(souci)}</p>}
				<p className="discret">{fr(T.environ(octets))}</p>
				<Bouton onClick={fermer}>{RENONCER}</Bouton>
				<Bouton genre="fort" icone={Upload} enCours={part} aria-disabled={eteint || undefined} onClick={() => void envoyer()}>{T.EXPORTER}</Bouton>
			</div>
		)}>
			<div className="export">
				{son === null && <figure>
					<div style={{ '--format': apercu.format } as CSSProperties}><canvas ref={apercu.toile} hidden={apercu.panne} aria-hidden /></div>
					<figcaption className="petit discret">{T.dureeEtCadre(apercu.dureeS, largeur, hauteur)}</figcaption>
				</figure>}
				<div>
					<Champ nom={T.NOM} valeur={nom} max={NOM_CARACTERES} quand={(neuf) => changer({ nom: neuf })} erreur={nom.trim() !== '' ? null : son === null ? T.SANS_NOM : T.SON_SANS_NOM} aide={(choix.dossier !== null ? T.enregistreAilleurs : !deja ? T.enregistreSous : son === null ? T.dejaLa : T.sonDejaLa)(fichier)} />
					<DossierExport video={video} choisi={choix.dossier} quand={(dossier) => changer({ dossier })} />
					<Reglage nom={T.FICHIER} textes={T.FICHIERS} valeur={choix.format} quand={(format) => changer({ format })} />
					{son === null && <>
						<Reglage nom={T.TAILLE} textes={T.TAILLES} valeur={choix.taille} quand={(taille) => changer({ taille })} />
						<Reglage nom={CADENCE} textes={Object.fromEntries(cadences.map((une) => [une, String(une)]))} valeur={String(imagesParS)} quand={(une) => changer({ imagesParS: Number(une) })} />
						<Reglage nom={T.QUALITE} textes={T.QUALITES} valeur={choix.qualite} quand={(qualite) => changer({ qualite })} />
						{sousTitres && <Interrupteur nom={T.SOUS_TITRES_A_PART} valeur={choix.srt} quand={(srt) => changer({ srt })} />}
						{aRanger && <Interrupteur nom={T.RANGER} valeur={choix.ranger} quand={(ranger) => changer({ ranger })} />}
					</>}
				</div>
			</div>
			{avertissements(vu, son !== null).map((texte) => <p key={texte} className="avertit petit"><TriangleAlert className="icone petite" aria-hidden />{fr(texte)}</p>)}
			<p className="petit discret">{fr(son === null ? T.CONTINUER : T.CONTINUER_SON)}</p>
		</Feuille>
	);
}
