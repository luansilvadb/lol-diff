// The boundary's rules, without a DOM: React's part (calling them) is left out.
import { describe, expect, it, vi } from 'vitest';
import { ErrorBoundary } from '../../../src/shared/ui/ErrorBoundary';

const failed = { failure: { error: new Error('boom') } };
const fine = { failure: null };

function boundary(resetKey: unknown, state: typeof failed | typeof fine) {
  const b = new ErrorBoundary({ resetKey, children: 'content', fallback: () => 'notice' });
  b.state = state;
  const setState = vi.fn();
  b.setState = setState;
  return { b, setState };
}

describe('ErrorBoundary', () => {
  it('draws the content until something in it throws, then the fallback', () => {
    expect(boundary('a', fine).b.render()).toBe('content');
    expect(boundary('a', failed).b.render()).toBe('notice');
  });

  it('counts a thrown undefined as a failure', () => {
    expect(ErrorBoundary.getDerivedStateFromError(undefined)).toEqual({ failure: { error: undefined } });
  });

  it('draws nothing when it has no fallback', () => {
    const b = new ErrorBoundary({ resetKey: 'a', children: 'content' });
    b.state = failed;
    expect(b.render()).toBeNull();
  });

  it('tries the content again when the key changes under a failure', () => {
    const { b, setState } = boundary('b', failed);
    b.componentDidUpdate({ resetKey: 'a', children: 'content' }, failed);
    expect(setState).toHaveBeenCalledWith(fine);
  });

  it('keeps the failure while the key is the same', () => {
    const { b, setState } = boundary('a', failed);
    b.componentDidUpdate({ resetKey: 'a', children: 'content' }, failed);
    expect(setState).not.toHaveBeenCalled();
  });

  it('keeps a failure caused by the very change of key, instead of looping', () => {
    const { b, setState } = boundary('b', failed);
    b.componentDidUpdate({ resetKey: 'a', children: 'content' }, fine);
    expect(setState).not.toHaveBeenCalled();
  });
});
