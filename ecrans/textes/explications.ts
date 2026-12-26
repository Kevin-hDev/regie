// Ce que chaque page dit d'elle-même : à quoi elle sert, d'où vient ce qu'elle montre, quoi y faire.
import { REMPLIR } from './automations.ts';
import { NOTER_LES_CHIFFRES } from './chiffres.ts';
import { TITRES } from './ecrans.ts';
import { AJOUTER, NE_PLUS_REFAIRE } from './erreurs.ts';
import { EN_FAIRE_UNE_VIDEO } from './idees.ts';
import { ONGLETS } from './video.ts';

export type Explication = { sert: string; vient: string; faire: string };
export const QUESTIONS: Record<keyof Explication, string> = { sert: 'À quoi ça sert', vient: "D'où ça vient", faire: 'Quoi faire' };
export const EXPLIQUER = 'Expliquer cette page';
export const FERMER = "Fermer l'explication";

const COPIE = 'Des fichiers que tu ajoutes. Régie en garde une copie dans son dossier.';

/** Par adresse de page. Les réglages, la recherche et une vidéo ouverte n'en ont pas. */
export const EXPLICATIONS: Record<string, Explication> = {
	accueil: {
		sert: "Ce qui t'attend aujourd'hui, ce qui sort bientôt, et ce que ton IA a fait pendant ton absence.",
		vient: 'Des dossiers que tu as montrés à Régie, et de ce que ton IA et toi y avez noté.',
		faire: "Clique sur une ligne : elle mène au travail qu'elle compte. Si ton IA a posé une question, réponds ici, elle lira ta réponse.",
	},
	'videos/a-trier': {
		sert: 'Les vidéos que Régie a trouvées dans tes dossiers, et dont personne ne lui a encore dit où elles en sont.',
		vient: "De tes dossiers. Régie les lit, elle n'y déplace rien.",
		faire: "Donne une étape à chacune. Tu peux en choisir plusieurs à la fois, ou demander à ton IA : elle s'aide du nom des dossiers.",
	},
	'videos/finir': {
		sert: 'Les vidéos en cours de fabrication.',
		vient: "De l'étape donnée à chaque vidéo. Tu choisis tes étapes dans les réglages.",
		faire: "Ouvre une vidéo pour voir ce qu'il lui manque : script, musique, couverture, légende. Puis passe-la à l'étape suivante : à la dernière, elle est prête.",
	},
	'videos/pretes': {
		sert: 'Les vidéos terminées, qui attendent un jour de sortie.',
		vient: "De la dernière étape de tes listes : une vidéo qui y arrive passe ici. Tu choisis tes étapes dans les réglages.",
		faire: `Choisis le jour où elle sort, dans son onglet « ${ONGLETS.sorties} » ou au calendrier. Elle passe alors dans « ${TITRES.programmees} ».`,
	},
	'videos/toutes': {
		sert: 'Toutes tes vidéos, même celles que tu as abandonnées.',
		vient: "De tes dossiers : une vidéo par dossier ou par fichier, comme tu l'as choisi en les ajoutant.",
		faire: "Cherche, filtre, ou choisis plusieurs vidéos pour changer leur étape d'un coup.",
	},
	'videos/programmees': {
		sert: "Les vidéos qui ont une date de sortie, la plus proche d'abord.",
		vient: `Du calendrier, et de l'onglet « ${ONGLETS.sorties} » de chaque vidéo. Si tu connectes Metricool, ce que tu y as programmé arrive aussi.`,
		faire: "Publie toi-même la vidéo le jour venu, ou laisse faire l'outil dont tu te sers. Régie te demandera ensuite si elle est en ligne.",
	},
	'videos/publiees': {
		sert: 'Les vidéos déjà sorties.',
		vient: "De toi, de ton IA, ou de Metricool si tu l'as connecté.",
		faire: 'Ouvre une vidéo pour garder son lien et noter ses chiffres.',
	},
	calendrier: {
		sert: 'Ce qui sort, jour par jour et réseau par réseau.',
		vient: "Des dates posées ici ou dans une vidéo, et de Metricool si tu l'as connecté. Rien ne part d'ici vers tes comptes.",
		faire: 'Clique sur un jour pour y poser une vidéo. Pour changer sa date, glisse-la sur un autre jour.',
	},
	chiffres: {
		sert: "Ce que chaque vidéo a donné une fois sortie : vues, J'aime, temps regardé.",
		vient: "De Metricool, que Régie lit elle-même si tu l'as connecté. Sinon, de ce que tu recopies depuis tes réseaux, ou de ton IA si elle a accès à tes statistiques.",
		faire: `Ouvre une vidéo sortie, onglet « ${ONGLETS.sorties} », puis « ${NOTER_LES_CHIFFRES} ». Un chiffre que tu n'as pas reste « pas noté », jamais zéro.`,
	},
	retours: {
		sert: "Ce qu'il faut changer dans tes vidéos, à l'instant exact où ça se voit.",
		vient: 'De ce que tu écris en regardant une vidéo, avec la touche R.',
		faire: `Ton IA lit ces retours, corrige et répond. Sa réponse est dans la vidéo, onglet « ${ONGLETS.retours} » : si le résultat ne te va pas, rouvre le retour.`,
	},
	automations: {
		sert: "Les réponses qui partent toutes seules en message privé : quelqu'un commente un mot, il reçoit ton lien.",
		vient: 'De Fewchat, que Régie sait lire elle-même, ou de ton IA, qui lit ton outil et note tout ici.',
		faire: `Choisis l'une de ces deux façons avec « ${REMPLIR} ». Pour créer, changer ou couper une automation, passe par ton outil : Régie ne fait que les montrer.`,
	},
	idees: {
		sert: 'Les idées de vidéos, et les premières phrases qui donnent envie de rester.',
		vient: 'De ce que ton IA et toi notez ici.',
		faire: `Note l'idée tout de suite, en une phrase. Le jour venu, « ${EN_FAIRE_UNE_VIDEO} » crée son dossier et son script.`,
	},
	musiques: {
		sert: 'Les musiques que tu peux poser sous tes vidéos, avec leur licence.',
		vient: COPIE,
		faire: "Choisis un morceau, puis appuie sur Espace pour l'écouter. Note sa licence une fois : Régie te préviendra avant qu'elle finisse.",
	},
	bruitages: {
		sert: 'Les sons courts à placer dans tes vidéos, avec leur licence.',
		vient: COPIE,
		faire: `Choisis un bruitage, puis appuie sur Espace pour l'écouter. Il se pose depuis l'onglet « ${ONGLETS.musique} » d'une vidéo.`,
	},
	images: {
		sert: "Les images que tu réutilises d'une vidéo à l'autre, avec leur licence.",
		vient: COPIE,
		faire: "Ajoute une image, note d'où elle vient. Pour ton montage, reprends-la dans le dossier de Régie : « Bibliothèque », puis « Images ».",
	},
	outils: {
		sert: 'De quoi alléger, convertir, recadrer une vidéo ou régler son volume.',
		vient: "Des fichiers que tu déposes ici. L'original ne change jamais.",
		faire: "Dépose un fichier, choisis ce que tu veux en faire. Le nouveau se pose à côté de l'ancien, ou dans le dossier de Régie si l'ancien n'est pas dans tes dossiers de vidéos.",
	},
	menage: {
		sert: 'Les fichiers en double et les gros fichiers oubliés, qui prennent de la place pour rien.',
		vient: 'De tes dossiers, au moment où tu lances la recherche.',
		faire: "Lance la recherche, puis choisis ce qui part. Ces fichiers vont à la corbeille de l'ordinateur, d'où tu peux les reprendre.",
	},
	erreurs: {
		sert: 'Les erreurs que tu ne veux plus revoir dans tes vidéos.',
		vient: `De toi : le bouton « ${NE_PLUS_REFAIRE} » d'un retour, ou « ${AJOUTER} ».`,
		faire: "Écris chaque erreur en une phrase. Régie te la rappelle au contrôle d'une vidéo, et ton IA la lit avant de travailler.",
	},
};

export const CHEMIN = "Le chemin d'une vidéo :";
/** « geste » : ce que l'utilisateur fait lui-même, sans page pour ça. */
export const ETAPES_DU_CHEMIN: { nom: string; geste?: boolean }[] = [
	{ nom: 'tes dossiers' }, { nom: TITRES.aTrier }, { nom: TITRES.finir }, { nom: TITRES.pretes }, { nom: TITRES.programmees }, { nom: 'tu la publies', geste: true }, { nom: TITRES.publiees }, { nom: TITRES.chiffres },
];
