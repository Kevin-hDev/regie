// Une vidéo et ses retours ouverts. Son détail n'est lu que lorsqu'elle approche de l'écran.
import { Check, ShieldAlert } from 'lucide-react';
import { useCallback, useState } from 'react';
import { Affiche } from '../../composants/Affiche.tsx';
import { useAvis } from '../../composants/Avis.tsx';
import { BoutonIcone } from '../../composants/Bouton.tsx';
import { garderClavier } from '../../composants/clavier.ts';
import { Zone } from '../../composants/Zone.tsx';
import { lien, lienVideo } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Retour } from '../../plateforme/contrat/Retour.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { NE_PLUS_REFAIRE } from '../../textes/erreurs.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/retours.ts';
import { horloge } from '../../textes/temps.ts';
import { NePlusRefaire } from '../erreurs/NePlusRefaire.tsx';

const auRetour = (video: string, retour: string) => lien(`video/${encodeURIComponent(video)}?onglet=retours&retour=${encodeURIComponent(retour)}`);

export function UneVideo({ video }: { video: VideoVue }) {
	const [vue, setVue] = useState(false);
	const [refaire, setRefaire] = useState<Retour | null>(null);
	const approche = useCallback((element: HTMLElement | null) => {
		if (element === null) return;
		const veille = new IntersectionObserver(([{ isIntersecting }]) => { if (isIntersecting) { setVue(true); veille.disconnect(); } }, { rootMargin: '300px' });
		veille.observe(element);
		return () => veille.disconnect();
	}, []);
	const { donnees, etat, reessayer } = useLecture({ type: 'video', video: video.id }, { actif: vue });
	const plateforme = usePlateforme();
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation(video.id);
	const dire = useAvis();
	const fait = async (retour: Retour, bouton: HTMLElement) => {
		// Le retour suivant est peut-être celui d'une autre vidéo.
		const tous = [...document.querySelectorAll<HTMLElement>('.ses-retours li .fait')];
		const rang = tous.indexOf(bouton);
		const rendre = garderClavier(bouton, [tous[rang + 1], tous[rang - 1]]);
		try {
			direAvecAnnuler(T.MARQUE_FAIT, await agir({ type: 'modifier_retour', video: video.id, retour: retour.id, texte: null, etat: 'fait', reponse: null }));
			rendre();
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};
	const ouverts = donnees?.fiche.retours.filter(({ etat: un }) => un === 'ouvert').sort((un, autre) => un.instant_s - autre.instant_s) ?? [];
	return (
		<li ref={approche} className="video-a-retoucher" style={{ '--reserve': video.retours_ouverts } as React.CSSProperties}>
			<a className="tete-video" href={lienVideo(video.id, 'retours')}>
				<Affiche petite adresse={video.affiche && plateforme.media(video.affiche)} />
				<h2 className="coupe">{fr(video.titre)}</h2>
			</a>
			<div className="ses-retours">
				<Zone etat={etat} vide={donnees === undefined} siVide={null} reessayer={reessayer}>
					<ul>
						{ouverts.map((retour) => (
							<li key={retour.id}>
								<a href={auRetour(video.id, retour.id)} aria-label={fr(T.ouvrirAu(video.titre, horloge(retour.instant_s)))}>
									<span className="instant">{horloge(retour.instant_s)}</span>
								</a>
								<p className="texte-libre">{retour.texte}{retour.par === 'ia' && <span className="par-ia">{T.PAR_IA}</span>}</p>
								<BoutonIcone icone={ShieldAlert} nom={NE_PLUS_REFAIRE} onClick={() => setRefaire(retour)} />
								<BoutonIcone icone={Check} className="fait" nom={T.FAIT} onClick={({ currentTarget }) => void fait(retour, currentTarget)} />
							</li>
						))}
					</ul>
				</Zone>
			</div>
			{refaire && <NePlusRefaire depart={{ phrase: refaire.texte, exemple: { video: video.id, instant_s: refaire.instant_s }, verification: { type: 'a_regarder' } }} fermer={() => setRefaire(null)} />}
		</li>
	);
}
