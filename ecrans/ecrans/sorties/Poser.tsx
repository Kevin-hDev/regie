// Poser une vidéo au calendrier : laquelle, puis quand et où.
import { useRef, useState } from 'react';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import type { Jour } from '../../textes/jours.ts';
import * as T from '../../textes/sorties.ts';
import { ChoisirVideo } from '../videos/ChoisirVideo.tsx';
import { Planifier } from './Planifier.tsx';

export function Poser({ jour, quandFerme }: { jour?: Jour; quandFerme: () => void }) {
	const [video, setVideo] = useState<VideoVue | null>(null);
	const mots = useRef('');
	if (video !== null) return <Planifier video={video} jour={jour} changerVideo={() => setVideo(null)} quandFerme={quandFerme} />;
	return <ChoisirVideo titre={T.CHOISIR_VIDEO} nom={T.VIDEOS_A_POSER} motsGardes={mots} quandChoisie={setVideo} quandFerme={quandFerme} />;
}
