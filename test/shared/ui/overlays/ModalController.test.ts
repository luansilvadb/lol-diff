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
