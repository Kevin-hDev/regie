// Le fil d'export vu du dehors, dans la page des essais comme dans les écrans construits.
import type { Page } from '@playwright/test';

/** Ce navigateur n'a pas l'encodeur matériel que Régie demande, et passerait toujours au secours : son fil reçoit le droit de coder par le processeur. */
export const coderSansMateriel = (page: Page) => page.route(/\/(travail-[^/]*\.js|encodeur\.ts)/, async (route) => {
	const reponse = await route.fetch();
	await route.fulfill({ response: reponse, body: (await reponse.text()).replace(/(hardwareAcceleration: ?.)prefer-hardware/, '$1no-preference') });
});

/** À poser avant la page : retient chaque départ d'un fil. */
export const suivreLesFils = (page: Page) => page.addInitScript(() => {
	const dire = Worker.prototype.postMessage;
	const vus: boolean[] = [];
	Object.assign(window, { vus });
	Worker.prototype.postMessage = function (this: Worker, message: { quoi: string; secours: boolean }) {
		if (message.quoi === 'commencer') vus.push(message.secours);
		dire.call(this, message as never);
	} as typeof dire;
});
/** Un par fil parti depuis l'ouverture de la page : `true` par le secours. */
export const vus = (page: Page) => page.evaluate(() => (window as unknown as { vus: boolean[] }).vus);
