// L'écran d'un montage : ce qu'on peut y ajouter à gauche, le lecteur au centre, les pistes dessous. Les réglages s'y ajouteront.
import { Bandeau } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import { useLecteurMontage } from '../../montage/useLecteurMontage.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { MontageVu } from '../../plateforme/contrat/MontageVu.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { TROP_RECENT } from '../../textes/montage.ts';
import { Ajouter } from './Ajouter.tsx';
import { EtatsMontage } from './EtatsMontage.tsx';
import { FeuilleAilleurs } from './FeuilleAilleurs.tsx';
import { Lecteur } from './Lecteur.tsx';
import { PistesVides } from './MontageVide.tsx';
import { PistesMontage } from './pistes/PistesMontage.tsx';
import { usePlace } from './pistes/usePlace.ts';
import { useApport } from './useApport.ts';
import { useDepuisVolets } from './useDepuisVolets.ts';
import { useMenuAuClavier } from './useMenuAuClavier.ts';
import { useMontage } from './useMontage.ts';
import './montage.css';

function Ouvert({ recu, titre }: { recu: MontageVu; titre: string }) {
	const montage = useMontage(recu);
	const plateforme = usePlateforme();
	const lecteur = useLecteurMontage(montage.vu, (media) => plateforme.media(media));
	const apport = useApport(montage, lecteur.instant);
	const depuis = useDepuisVolets(montage, lecteur.instant);
	usePlace(montage, lecteur);
	useMenuAuClavier();
	const vide = montage.vu.montage.plans.length === 0 && montage.vu.montage.pistes.every(({ parties }) => parties.length === 0);
	return (
		<main className="montage" tabIndex={-1} aria-label={titre}>
			<h1 className="lu-seulement">{titre}</h1>
			{montage.vu.lecture_seule && <Bandeau texte={TROP_RECENT} />}
			<Ajouter montage={montage} apport={apport} instant={lecteur.instant} prendre={depuis.prendre} />
			<Lecteur montage={montage} lecteur={lecteur} />
			{vide ? <PistesVides /> : <PistesMontage montage={montage} lecteur={lecteur} retrouver={(media) => void apport.choisir(media)} depuis={depuis} />}
			{depuis.tirage && <p className="fantome" style={{ left: depuis.tirage.x, top: depuis.tirage.y }} aria-hidden>{depuis.tirage.objet.nom}</p>}
			{apport.demande && <FeuilleAilleurs demande={apport.demande} apport={apport} />}
		</main>
	);
}

export function Montage({ id }: { id: string }) {
	const lu = useLecture({ type: 'lire_montage', video: id });
	const titre = useLecture({ type: 'videos' }).donnees?.find((video) => video.id === id)?.titre ?? TITRES.video;
	if (lu.donnees?.type === 'ouvert') return <Ouvert recu={lu.donnees.vu} titre={titre} />;
	return <EtatsMontage video={id} titre={titre} lu={lu} />;
}
