// Ce que Régie trouve dans un dossier, avant de l'ajouter. Au premier lancement, aux réglages et au dépôt.
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { Capsule } from '../../composants/Capsule.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Decoupe } from '../../plateforme/contrat/Decoupe.ts';
import type { Proposition } from '../../plateforme/contrat/Proposition.ts';
import type { Role } from '../../plateforme/contrat/Role.ts';
import type { ErreurRegie } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import { AUCUN_ROLE, DECOUPE, DECOUPES, DOSSIER_VIDE, EXAMEN, ROLES, TRONQUE, autres, fichiersDe, laisses, trouvees } from '../../textes/lancement.ts';
import './lancement.css';

const MONTREES = 5;

export function useExamen(lieu: string) {
	const plateforme = usePlateforme();
	const [voulue, setVoulue] = useState<Decoupe | null>(null);
	const { data, error, isFetching, isPlaceholderData, refetch } = useQuery<Proposition, ErreurRegie>({
		queryKey: ['examen', lieu, voulue],
		queryFn: () => plateforme.agir({ type: 'examiner_source', lieu, decoupe: voulue }),
		placeholderData: keepPreviousData,
		gcTime: 0,
	});
	const decoupe = voulue ?? data?.decoupe ?? 'dossier';
	/** Ce qui est prêt à être ajouté : un examen fini, avec au moins une vidéo. */
	const pret = data !== undefined && !isPlaceholderData && error === null && data.videos.length > 0 ? data : null;
	return { proposition: data, pret, decoupe, choisirDecoupe: setVoulue, etat: { confirme: data !== undefined, lent: false, erreur: error }, enCours: isFetching, reessayer: () => void refetch() };
}

export function ExamenSource({ examen: { proposition, decoupe, choisirDecoupe, etat, enCours, reessayer } }: { examen: ReturnType<typeof useExamen> }) {
	const videos = proposition?.videos ?? [];
	return (
		<div className="examen" aria-busy={enCours || undefined}>
			{proposition && <p className="discret petit coupe">{proposition.lieu}</p>}
			<Capsule pleine nom={DECOUPE} valeur={decoupe} quand={choisirDecoupe} choix={(['dossier', 'fichier'] as const).map((valeur) => ({ valeur, texte: DECOUPES[valeur] }))} />
			<p className="lu-seulement" role="status">{enCours ? EXAMEN : proposition && trouvees(videos.length)}</p>
			<Zone etat={proposition ? { ...etat, confirme: true } : etat} vide={!proposition} siVide={null} reessayer={reessayer}>
				{enCours && <p className="discret petit">{EXAMEN}</p>}
				{videos.length === 0 ? <p>{fr(DOSSIER_VIDE)}</p> : (
					<>
						<h2>{fr(trouvees(videos.length))}</h2>
						<ul className="trouvees">
							{videos.slice(0, MONTREES).map((video) => (
								<li key={video.dossier + video.titre}>
									<b className="coupe">{fr(video.titre)}</b>
									<span className="discret petit">{fichiersDe(video.fichiers)}</span>
									<span className="discret petit roles">{(Object.keys(ROLES) as Role[]).filter((role) => video.pieces[role]).map((role) => `${ROLES[role]} : ${video.pieces[role]}`).join(' · ') || AUCUN_ROLE}</span>
								</li>
							))}
						</ul>
						{videos.length > MONTREES && <p className="discret petit">{autres(videos.length - MONTREES)}</p>}
					</>
				)}
				{proposition && proposition.laisses > 0 && <p className="discret petit">{fr(laisses(proposition.laisses))}</p>}
				{proposition?.tronque && <p className="discret petit">{fr(TRONQUE)}</p>}
			</Zone>
		</div>
	);
}
