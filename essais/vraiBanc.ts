// Les vraies commandes derrière les écrans construits : un banc et des dossiers neufs par essai.
import { spawn, type ChildProcess } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { createInterface } from 'node:readline';
import { test as base } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import { DEJA_LUES } from './dejaLues.ts';
import type { Reponse } from '../ecrans/plateforme/contrat/Reponse.ts';
import { copieMarquee, media } from './medias.ts';

const DEPART_MS = 15_000;
/** Régie laisse tranquille un fichier écrit à l'instant : ceux des essais sont finis depuis longtemps. */
const ANCIEN_S = 1_700_000_000;

type Rendu<T extends Action['type']> = Extract<Reponse, { type: T }>['donnees'];

/** release : ce que la personne aura, pour les essais qui mesurent. */
type Profil = 'debug' | 'release';

export class VraiBanc {
	readonly racine = realpathSync(mkdtempSync(path.join(tmpdir(), 'regie-essai-')));
	adresse = '';
	/** Options du banc en plus, à poser avant `lancer`. */
	options: string[] = [];
	#processus: ChildProcess | null = null;
	#minute = 0;
	#programme: string;

	constructor(profil: Profil) {
		this.#programme = `target/${profil}/regie-banc`;
	}

	chemin = (relatif: string) => path.join(this.racine, relatif);

	/** Un film ou une image, au contenu unique : Régie reconnaît un fichier déplacé à son contenu. */
	film(relatif: string, nom = 'h264.mp4'): void {
		mkdirSync(path.dirname(this.chemin(relatif)), { recursive: true });
		if (nom.endsWith('.jpg')) copyFileSync(media(nom), this.chemin(relatif));
		else copieMarquee(nom, this.chemin(relatif), relatif);
		this.vieillir(relatif);
	}

	texte(relatif: string, contenu: string): void {
		mkdirSync(path.dirname(this.chemin(relatif)), { recursive: true });
		writeFileSync(this.chemin(relatif), contenu);
		this.vieillir(relatif);
	}

	vieillir(relatif: string): void {
		const date = ANCIEN_S + 60 * this.#minute++;
		utimesSync(this.chemin(relatif), date, date);
	}

	empreintes(relatif: string): Record<string, string> {
		const fichiers = readdirSync(this.chemin(relatif), { recursive: true, withFileTypes: true }).filter((entree) => entree.isFile());
		return Object.fromEntries(fichiers.map((entree) => path.join(entree.parentPath, entree.name)).sort()
			.map((lieu) => [path.relative(this.racine, lieu), createHash('sha256').update(readFileSync(lieu)).digest('hex')]));
	}

	/** `choix` : le dossier que rend « Choisir un dossier ». Relancer garde les données. */
	async lancer(choix: string): Promise<void> {
		await this.arreter();
		const manque = [this.#programme, 'dist/index.html'].find((lieu) => !existsSync(lieu));
		if (manque) throw new Error(`${manque} manque : lance « npm run banc ».`);
		for (const dossier of ['donnees', 'perso', choix]) mkdirSync(this.chemin(dossier), { recursive: true });
		const ecoute = existsSync(this.chemin('ecoute')) ? ['--ecoute', this.chemin('ecoute')] : [];
		// Une corbeille qui n'est qu'un dossier, et une page de téléphone qui n'écoute que cet ordinateur.
		const dehors = ['--corbeille', this.chemin('corbeille'), '--telephone', '127.0.0.1'];
		const processus = spawn(this.#programme, ['--donnees', this.chemin('donnees'), '--personnel', this.chemin('perso'), '--choix', this.chemin(choix), '--ecrans', 'dist', ...dehors, ...ecoute, ...this.options], { stdio: ['pipe', 'pipe', 'inherit'] });
		this.#processus = processus;
		this.adresse = await new Promise((pret, rate) => {
			const minuteur = setTimeout(() => rate(new Error("Le banc n'a pas donné son adresse.")), DEPART_MS);
			processus.once('error', rate);
			processus.once('exit', (code) => rate(new Error(`Le banc s'est arrêté avant de répondre (${code}).`)));
			createInterface(processus.stdout!).once('line', (ligne) => { clearTimeout(minuteur); pret(ligne); });
		});
	}

	async arreter(): Promise<void> {
		const processus = this.#processus;
		this.#processus = null;
		if (!processus || processus.exitCode !== null) return;
		const fini = new Promise((suite) => processus.once('exit', suite));
		processus.stdin!.end();
		const minuteur = setTimeout(() => processus.kill('SIGKILL'), DEPART_MS);
		await fini;
		clearTimeout(minuteur);
	}

	async #demander<T>(route: string, corps?: unknown): Promise<T> {
		const reponse = await fetch(this.adresse + route, corps === undefined ? {} : { method: 'POST', body: JSON.stringify(corps) });
		const lu = await reponse.json();
		if (!reponse.ok) throw new Error(`${route} : ${JSON.stringify(lu)}`);
		return lu as T;
	}

	agir = async <T extends Action['type']>(action: Extract<Action, { type: T }>) => (await this.#demander<Reponse>('/agir', action)).donnees as Rendu<T>;
	deposer = (...relatifs: string[]) => this.#demander<string[]>('/deposer', relatifs.map(this.chemin));
	gestes = () => this.#demander<Record<string, unknown>[]>('/gestes');

	id = async (titre: string) => {
		const trouvee = (await this.agir<'videos'>({ type: 'videos' })).find((video) => video.titre === titre);
		if (!trouvee) throw new Error(`Aucune vidéo « ${titre} ».`);
		return trouvee.id;
	};

	fiche = async (titre: string) => (await this.agir<'video'>({ type: 'video', video: await this.id(titre) })).fiche;

	/** Le premier lancement, sans les écrans : pour les parcours qui commencent après lui. */
	async preparer(source: string, decoupe: 'dossier' | 'fichier', choix = source): Promise<void> {
		await this.lancer(choix);
		const { propose } = await this.agir<'demarrage'>({ type: 'demarrage' });
		await this.agir<'choisir_atelier'>({ type: 'choisir_atelier', lieu: propose, modele: 'video_courte' });
		const [lieu] = await this.deposer(source);
		await this.agir<'ajouter_source'>({ type: 'ajouter_source', lieu: lieu!, nom: path.basename(source), decoupe, ignores: [] });
	}

	async effacer(): Promise<void> {
		await this.arreter();
		rmSync(this.racine, { recursive: true, force: true });
	}
}

export const test = base.extend<{ profil: Profil; reel: VraiBanc }>({
	profil: ['debug', { option: true }],
	// Chaque banc a son port, donc sa mémoire : la configuration ne peut pas la remplir d'avance. Une page vide n'en a pas.
	context: async ({ context }, suite) => {
		await context.addInitScript(({ name, value }) => { if (location.protocol === 'http:' && localStorage.getItem(name) === null) localStorage.setItem(name, value); }, DEJA_LUES);
		await suite(context);
	},
	reel: async ({ profil }, suite) => {
		const reel = new VraiBanc(profil);
		try {
			await suite(reel);
		} finally {
			await reel.effacer();
		}
	},
});
