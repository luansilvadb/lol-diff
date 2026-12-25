import { describe, expect, it } from 'vitest';
import { ModalController } from '../../../../src/shared/ui/overlays/ModalController';

describe('ModalController.confirm', () => {
  it('names the action on the button and resolves true when it is taken', async () => {
    const modal = new ModalController();
    const answer = modal.confirm('Apagar?', 'Some para sempre.', 'Apagar partida');
    expect(modal.store.get().modal?.confirm?.label).toBe('Apagar partida');
    modal.store.get().modal?.confirm?.yes();
    await expect(answer).resolves.toBe(true);
    expect(modal.store.get().modal).toBeNull();
  });

  it('resolves false however else it is closed', async () => {
    const modal = new ModalController();
    const answer = modal.confirm('Apagar?', 'Some para sempre.', 'Apagar partida');
    modal.close();
    await expect(answer).resolves.toBe(false);
  });
});

describe('ModalController.openWhen', () => {
  const window = (title: string) => () => ({ title, body: null });

  async function opening() {
    const modal = new ModalController();
    let ready!: () => void;
    const done = modal.openWhen(new Promise<void>((resolve) => { ready = resolve; }), window('waiting'));
    return { modal, arrive: async () => { ready(); await done; return modal.store.get().modal?.title; } };
  }

  it('opens once what it waits for is there', async () => {
    const { modal, arrive } = await opening();
    expect(modal.store.get().modal).toBeNull();
    await expect(arrive()).resolves.toBe('waiting');
  });

  it('is abandoned when anything else is asked of the modal meanwhile, also with none open', async () => {
    const asked: [string | undefined, (modal: ModalController) => unknown][] = [
      [undefined, (modal) => modal.close()],
      ['other', (modal) => modal.open(window('other')())],
      ['newer', (modal) => modal.openWhen(Promise.resolve(), window('newer'))],
    ];
    for (const [left, ask] of asked) {
      const { modal, arrive } = await opening();
      await ask(modal);
      await expect(arrive()).resolves.toBe(left);
    }
  });
});
