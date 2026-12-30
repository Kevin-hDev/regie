// L'écran d'un montage : ce qu'on peut y ajouter à gauche, le lecteur au centre, les réglages à droite, les pistes dessous.
import { useEffect, useMemo, useState, type KeyboardEvent } from 'react';
import { Bandeau } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import { OUVERTS } from '../../lecteur/useEspace.ts';
import { useLecteurMontage } from '../../montage/useLecteurMontage.ts';
import { useAdressesPolices } from './usePolices.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { MontageVu } from '../../plateforme/contrat/MontageVu.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { TROP_RECENT } from '../../textes/montage.ts';
import { Ajouter } from './Ajouter.tsx';
import { CadreDuDessus } from './dessus/CadreDuDessus.tsx';
import { CadreDuPlan } from './CadreDuPlan.tsx';
import { EtatsMontage } from './EtatsMontage.tsx';
import { BoutonExport, useExport } from './export/BoutonExport.tsx';
import { FeuilleExporter } from './export/FeuilleExporter.tsx';
import { FeuilleAilleurs } from './FeuilleAilleurs.tsx';
import { Lecteur } from './Lecteur.tsx';
import { PistesVides } from './MontageVide.tsx';
import { PistesMontage } from './pistes/PistesMontage.tsx';
import { usePlace } from './pistes/usePlace.ts';
import { planEnEntier, Recadrer } from './Recadrer.tsx';
import { Reglages } from './reglages/Reglages.tsx';
import { useApport } from './useApport.ts';
import { useDepuisVolets } from './useDepuisVolets.ts';
import { useMenuAuClavier } from './useMenuAuClavier.ts';
import { useMontage } from './useMontage.ts';
import { useVoletReglages } from './useVoletReglages.ts';
import './montage.css';

function Ouvert({ recu, titre }: { recu: MontageVu; titre: string }) {
	const montage = useMontage(recu);
	const plateforme = usePlateforme();
	const { vu, choisi, choisis } = montage;
	const [recadre, recadrer] = useState<Id | null>(null);
	useEffect(() => recadrer(null), [choisi]);
	const enEntier = recadre !== null && recadre === choisi ? recadre : null;
	const montre = useMemo(() => (enEntier === null ? vu : planEnEntier(vu, enEntier)), [vu, enEntier]);
	const lecteur = useLecteurMontage(montre, (media) => plateforme.media(media), useAdressesPolices());
	const apport = useApport(montage, lecteur.instant, lecteur.aller);
	const depuis = useDepuisVolets(montage, lecteur.instant);
	const volets = useVoletReglages(choisi ?? (choisis.size > 1 ? 'plusieurs' : null), montage.gardeDevant);
	const sortie = useExport(vu, lecteur);
	usePlace(montage, lecteur);
	useMenuAuClavier();
	const vide = vu.montage.plans.length === 0 && vu.montage.dessus.length === 0 && vu.montage.pistes.every(({ parties }) => parties.length === 0);
	// Échap sort d'abord de « Recadrer » ; le suivant, celui des pistes, laisse le plan.
	const surTouche = (evenement: KeyboardEvent) => {
		if (enEntier === null || evenement.key !== 'Escape' || evenement.defaultPrevented || document.querySelector(OUVERTS) !== null) return;
		evenement.preventDefault();
		recadrer(null);
	};
	return (
		<main ref={volets.ecran} className="montage" tabIndex={-1} aria-label={titre} data-devant={volets.devant ?? undefined} onKeyDown={surTouche}>
			<h1 className="lu-seulement">{titre}</h1>
			{vu.lecture_seule && <Bandeau texte={TROP_RECENT} />}
			<Ajouter montage={montage} apport={apport} instant={lecteur.instant} lecteur={lecteur} prendre={depuis.prendre} volets={volets} exporter={volets.devant !== null && <BoutonExport sortie={sortie} dansRail />} />
			<Lecteur montage={montage} lecteur={lecteur}>
				{enEntier === null ? <><CadreDuPlan montage={montage} lecteur={lecteur} /><CadreDuDessus montage={montage} lecteur={lecteur} /></> : <Recadrer montage={montage} lecteur={lecteur} id={enEntier} />}
			</Lecteur>
			<Reglages montage={montage} lecteur={lecteur} recadrage={{ ouvert: enEntier !== null, basculer: () => recadrer(enEntier === null ? choisi : null) }} exporter={volets.devant === null && <BoutonExport sortie={sortie} />} />
			{vide ? <PistesVides montage={montage} lecteur={lecteur} /> : <PistesMontage montage={montage} lecteur={lecteur} retrouver={(media) => void apport.choisir(media)} depuis={depuis} exporter={sortie.ouvrir} />}
			{depuis.tirage && <p className="fantome" style={{ left: depuis.tirage.x, top: depuis.tirage.y }} aria-hidden>{depuis.tirage.objet.nom}</p>}
			{apport.demande && <FeuilleAilleurs demande={apport.demande} apport={apport} />}
			{sortie.ouverte && <FeuilleExporter vu={vu} titre={titre} instant={lecteur.instant()} />}
		</main>
	);
}

export function Montage({ id }: { id: string }) {
	const lu = useLecture({ type: 'lire_montage', video: id });
	const titre = useLecture({ type: 'videos' }).donnees?.find((video) => video.id === id)?.titre ?? TITRES.video;
	if (lu.donnees?.type === 'ouvert') return <Ouvert recu={lu.donnees.vu} titre={titre} />;
	return <EtatsMontage video={id} titre={titre} lu={lu} />;
}
