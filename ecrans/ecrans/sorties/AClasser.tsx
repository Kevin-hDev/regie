// Tout ce qui était prévu est en ligne : la vidéo peut quitter « À finir ». Proposé, jamais fait tout seul.
import { Bouton } from '../../composants/Bouton.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { fr } from '../../textes/francais.ts';
import { CLASSER_EN_LIGNE, TOUT_EST_EN_LIGNE } from '../../textes/sorties.ts';
import { useClassement } from '../videos/classement.ts';

export function AClasser({ video, bref = false }: { video: VideoVue; /** Le bouton seul : la ligne dit déjà le reste. */ bref?: boolean }) {
	const listes = useLecture({ type: 'demarrage' }).donnees?.atelier?.fiche.listes ?? [];
	const { classer, enCours } = useClassement([video], listes);
	const bouton = <Bouton genre={bref ? 'normal' : 'fort'} enCours={enCours} onClick={() => void classer([video.id], { type: 'publiee' })}>{CLASSER_EN_LIGNE}</Bouton>;
	return bref ? bouton : <div className="a-classer"><p>{fr(TOUT_EST_EN_LIGNE)}</p>{bouton}</div>;
}
