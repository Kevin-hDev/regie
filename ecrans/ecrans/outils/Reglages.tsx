// Ce qu'on fait des fichiers de la liste : un outil, ses réglages, et un seul bouton qui lance.
import { useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { Curseur } from '../../composants/Curseur.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import type { Examen } from '../../donnees/useExamens.ts';
import { LUFS_DEPART, LUFS_MIN, OUTIL_LUFS_MAX } from '../../plateforme/contrat/bornes.ts';
import type { Cadrage } from '../../plateforme/contrat/Cadrage.ts';
import type { FormatFichier } from '../../plateforme/contrat/FormatFichier.ts';
import type { Outil } from '../../plateforme/contrat/Outil.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/outils.ts';
import { Cadre, type Point } from './Cadre.tsx';
import { Choix } from './Choix.tsx';
import { formatsPossibles, lireTaille, minimumMo, poidsAvec, raison, type Force, type Reglage } from './regles.ts';

const FORCES: Force[] = ['leger', 'moyen', 'fort'];

export function Reglages({ examens }: { examens: Examen[] }) {
	const { agir, enCours } = useAction();
	const client = useQueryClient();
	const [voulu, setVoulu] = useState<T.NomOutil>('alleger');
	const [force, setForce] = useState<Force | 'taille'>('leger');
	const [saisie, setSaisie] = useState('');
	const [format, setFormat] = useState<FormatFichier>('mp4');
	const [son, setSon] = useState<FormatFichier>('mp3');
	const [lufs, setLufs] = useState(LUFS_DEPART);
	const [cadrage, setCadrage] = useState<Cadrage['type']>('bandes');
	const [point, setPoint] = useState<Point>({ x: 0.5, y: 0.5 });
	const [refus, setRefus] = useState<string | null>(null);

	const lus = examens.flatMap(({ cible, fichier }) => (fichier ? [{ cible, fichier }] : []));
	const fichiers = lus.map(({ fichier }) => fichier);
	const enLecture = examens.some(({ fichier, erreur }) => !fichier && !erreur);
	const formats = formatsPossibles(fichiers);
	const reglageDe = (outil: T.NomOutil): Reglage => ({ force: 'taille', format: outil === 'extraire' ? son : formats[0] ?? 'mp4' });
	/** Pourquoi un outil ne vaut pour aucun fichier de la liste ; null : il vaut pour au moins un. */
	const inutile = (outil: T.NomOutil): string | null => {
		const raisons = fichiers.map((fichier) => raison(outil, fichier, reglageDe(outil)));
		if (raisons.includes(null)) return null;
		const [une] = raisons;
		return une ? une[0].toUpperCase() + une.slice(1) : T.PAS_D_OUTIL;
	};
	const noms = Object.keys(T.NOMS_OUTILS) as T.NomOutil[];
	const outil = inutile(voulu) === null ? voulu : noms.find((un) => inutile(un) === null) ?? voulu;

	// Un réglage qui ne vaut plus, parce que la liste a changé, laisse la place au premier qui vaut.
	const allegeables = fichiers.filter(({ genre, poids }) => genre !== 'image' && poids !== null);
	const forceValable = force === 'taille' || poidsAvec(force, allegeables) !== null ? force : FORCES.find((une) => poidsAvec(une, allegeables) !== null) ?? 'taille';
	const formatValable = formats.includes(format) ? format : formats[0] ?? 'mp4';
	const reglage: Reglage = { force: forceValable, format: outil === 'extraire' ? son : formatValable };
	const partants = lus.filter(({ fichier }) => raison(outil, fichier, reglage) === null);
	// Une raison n'est dite que si elle vaut pour tous ceux qui restent de côté.
	const [une, ...autres] = fichiers.flatMap((fichier) => raison(outil, fichier, reglage) ?? []);
	const ecarte = une === undefined ? null : autres.every((autre) => autre === une) ? une : T.RAISONS.diverses;

	const minimum = minimumMo(partants.map(({ fichier }) => fichier));
	const taille = lireTaille(saisie, minimum);
	const erreurTaille = taille.type === 'petite' ? T.tailleTropPetite(minimum) : taille.type === 'illisible' ? T.TAILLE_ILLISIBLE : taille.type === 'grande' ? T.TAILLE_TROP_GRANDE : null;
	const demande = (): Outil | null => {
		if (outil === 'alleger') {
			if (forceValable !== 'taille') return { type: 'alleger', comment: { type: forceValable } };
			return taille.type === 'juste' ? { type: 'alleger', comment: { type: 'taille', octets: taille.octets } } : null;
		}
		if (outil === 'convertir') return { type: 'convertir', vers: formatValable };
		if (outil === 'extraire') return { type: 'convertir', vers: son };
		if (outil === 'volume') return { type: 'volume', lufs };
		return { type: 'vertical', cadrage: cadrage === 'recadrer' ? { type: cadrage, ...point } : { type: cadrage } };
	};
	const pret = !enLecture && partants.length > 0 && demande() !== null;
	const lancer = () => {
		const fait = demande();
		if (!pret || fait === null) return;
		setRefus(null);
		agir({ type: 'transformer', fichiers: partants.map(({ cible }) => cible), outil: fait }).then(
			() => client.invalidateQueries({ queryKey: cleDe({ type: 'transformations' }) }),
			(cause: unknown) => setRefus(enErreur(cause).message),
		);
	};
	const video = partants.find(({ fichier }) => fichier.genre === 'video')?.fichier;

	return (
		<div className="reglages-outils">
			<Choix nom={T.QUOI} valeur={outil} quand={setVoulu} options={noms.map((valeur) => ({ valeur, texte: T.NOMS_OUTILS[valeur], raison: inutile(valeur) }))} />
			{outil === 'alleger' && fichiers.length > 0 && (
				<>
					<Choix nom={T.FORCE} valeur={forceValable} quand={setForce} options={[
						...FORCES.map((valeur) => {
							const somme = poidsAvec(valeur, allegeables);
							return { valeur, texte: T.FORCES[valeur], detail: somme === null ? T.DEJA_LEGER : T.auPlus(somme), raison: somme === null ? T.DEJA_LEGER : null };
						}),
						{ valeur: 'taille' as const, texte: T.FORCES.taille },
					]} />
					{forceValable === 'taille' && <Champ nom={T.TAILLE} valeur={saisie} quand={setSaisie} max={12} erreur={erreurTaille} aide={T.auMoins(minimum, partants.length > 1)} />}
				</>
			)}
			{outil === 'convertir' && <Choix nom={T.FORMAT} valeur={formatValable} quand={setFormat} options={formats.map((valeur) => ({ valeur, texte: T.nomFormat(valeur) }))} />}
			{outil === 'extraire' && <Choix nom={T.FORMAT} valeur={son} quand={setSon} options={(['mp3', 'wav'] as const).map((valeur) => ({ valeur, texte: T.nomFormat(valeur) }))} />}
			{outil === 'volume' && (
				<div>
					<Curseur nom={T.VOLUME} valeur={lufs} min={LUFS_MIN} max={OUTIL_LUFS_MAX} pas={1} texte={T.lufsEcrit(lufs)} quand={setLufs} />
					<p className="discret petit">{fr(T.RESEAUX_LUFS)}</p>
				</div>
			)}
			{outil === 'vertical' && (
				<>
					<Choix nom={T.CADRAGE} valeur={cadrage} quand={setCadrage} options={(['bandes', 'flou', 'recadrer'] as const).map((valeur) => ({ valeur, texte: T.CADRAGES[valeur] }))} />
					{cadrage === 'recadrer' && video && <Cadre fichier={video} point={point} quand={setPoint} />}
					{cadrage === 'recadrer' && partants.length > 1 && <p className="discret petit">{T.MEME_ENDROIT}</p>}
				</>
			)}
			{partants.length > 0 && partants.length < fichiers.length && ecarte !== null && <p className="discret">{T.surCombien(partants.length, fichiers.length, ecarte)}</p>}
			{enLecture && <p className="discret" role="status">{T.PAS_EXAMINES}</p>}
			{refus !== null && <p className="souci" role="alert">{fr(refus)}</p>}
			<Bouton genre="fort" enCours={enCours} aria-disabled={enCours || !pret || undefined} onClick={lancer}>{T.fabriquer(partants.length)}</Bouton>
		</div>
	);
}
