// Ce que Régie trouve dans un dossier, avant de l'ajouter. Au premier lancement, aux réglages et au dépôt.
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { useMemo, useState } from 'react';
import { Capsule } from '../../composants/Capsule.tsx';
import { Case } from '../../composants/Case.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Decoupe } from '../../plateforme/contrat/Decoupe.ts';
import type { Proposition } from '../../plateforme/contrat/Proposition.ts';
import type { UsageSource } from '../../plateforme/contrat/UsageSource.ts';
import type { ErreurRegie } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import { DECOCHER, DECOUPE, DECOUPES, DOSSIER_VIDE, EXAMEN, TOUTES, TRONQUE, aAjouter, laisses } from '../../textes/lancement.ts';
import { EN_SONS, EN_VIDEOS, QUESTION, nombreSons } from '../../textes/sons.ts';
import { Cartes } from './Cartes.tsx';
import { aIgnorer, estDehors, RACINE, trouveesDe, type Trouvee } from './choix.ts';
import { cochee, Trouvees } from './Trouvees.tsx';
import './lancement.css';

/** `depart` : ce qu'on avait déjà choisi pour ce dossier, quand on y revient. */
export function useExamen(lieu: string, depart?: { decoupe: Decoupe; ignores: string[]; usage?: UsageSource }) {
	const plateforme = usePlateforme();
	const [voulue, setVoulue] = useState<Decoupe | null>(depart?.decoupe ?? null);
	const [ignores, setIgnores] = useState(depart?.ignores ?? []);
	const [choisi, choisirUsage] = useState<UsageSource>(depart?.usage ?? 'sons');
	const { data, error, isFetching, isPlaceholderData, refetch } = useQuery<Proposition, ErreurRegie>({
		queryKey: ['examen', lieu, voulue],
		queryFn: () => plateforme.agir({ type: 'examiner_source', lieu, decoupe: voulue }),
		placeholderData: keepPreviousData,
		gcTime: 0,
	});
	const decoupe = voulue ?? data?.decoupe ?? 'dossier';
	const trouvees = useMemo(() => (data ? trouveesDe(data) : []), [data]);
	const sorties = useMemo(() => {
		const lieux = new Set(ignores);
		return new Set(trouvees.filter((trouvee) => estDehors(trouvee, lieux)));
	}, [trouvees, ignores]);
	const garder = (celles: Trouvee[], oui: boolean) => {
		const suivantes = new Set(sorties);
		celles.forEach((trouvee) => { if (oui) suivantes.delete(trouvee); else suivantes.add(trouvee); });
		setIgnores(aIgnorer(trouvees, (trouvee) => suivantes.has(trouvee)));
	};
	// La question ne se pose que pour un dossier sans aucune vidéo.
	const sons = (data?.sons_seuls ?? 0) > 0;
	const usage: UsageSource = sons ? choisi : 'videos';
	/** Ce qui est prêt à être ajouté : un examen fini, avec au moins une vidéo gardée, ou des sons dont on se servira. */
	const pret = data !== undefined && !isPlaceholderData && error === null && (usage === 'sons' || trouvees.length > sorties.size) ? data : null;
	return { sons, usage, choisirUsage, proposition: data, trouvees, dehors: (trouvee: Trouvee) => sorties.has(trouvee), garder, ignores: usage === 'sons' ? [] : ignores, pret, decoupe, choisirDecoupe: setVoulue, etat: { confirme: data !== undefined, lent: false, erreur: error }, enCours: isFetching, reessayer: () => void refetch() };
}

export function ExamenSource({ examen: { sons, usage, choisirUsage, proposition, trouvees, dehors, garder, decoupe, choisirDecoupe, etat, enCours, reessayer } }: { examen: ReturnType<typeof useExamen> }) {
	const compte = aAjouter(trouvees.filter((trouvee) => !dehors(trouvee)).length, trouvees.length);
	return (
		<div className="examen" aria-busy={enCours || undefined}>
			{proposition && <p className="discret petit coupe">{proposition.lieu}</p>}
			{sons && (
				<>
					<p>{fr(QUESTION)}</p>
					<Cartes nom={QUESTION} valeur={usage} quand={choisirUsage} choix={[{ valeur: 'sons', ...EN_SONS }, { valeur: 'videos', ...EN_VIDEOS }]} />
				</>
			)}
			{usage === 'videos' && <Capsule pleine nom={DECOUPE} valeur={decoupe} quand={choisirDecoupe} choix={(['dossier', 'fichier'] as const).map((valeur) => ({ valeur, texte: DECOUPES[valeur] }))} />}
			<p className="lu-seulement" role="status">{enCours ? EXAMEN : proposition && (usage === 'sons' ? nombreSons(proposition.sons_seuls) : compte)}</p>
			<Zone etat={proposition ? { ...etat, confirme: true } : etat} vide={!proposition} siVide={null} reessayer={reessayer}>
				{enCours && <p className="discret petit">{EXAMEN}</p>}
				{usage === 'sons' ? null : trouvees.length === 0 ? <p>{fr(DOSSIER_VIDE)}</p> : (
					<>
						<div className="trouvee">
							<Case nom={TOUTES} coche={cochee(trouvees, dehors)} quand={(oui) => garder(trouvees, oui)} />
							<h2>{fr(compte)}</h2>
						</div>
						<p className="discret petit">{fr(DECOCHER)}</p>
						<Trouvees key={proposition?.decoupe} trouvees={trouvees} ici={RACINE} dehors={dehors} garder={garder} />
					</>
				)}
				{usage === 'videos' && proposition && proposition.laisses > 0 && <p className="discret petit">{fr(laisses(proposition.laisses))}</p>}
				{proposition?.tronque && <p className="discret petit">{fr(TRONQUE)}</p>}
			</Zone>
		</div>
	);
}
