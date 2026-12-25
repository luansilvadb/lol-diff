// Runs a hook in React itself without a DOM library: with nothing to draw, React asks only a few
// things of the container and of the window.
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { ServicesProvider, type ServiceRegistry } from '../src/shared/hooks/services.tsx';

const quiet = () => {};
const document = { nodeType: 9, addEventListener: quiet, removeEventListener: quiet };

const container = () => ({
  nodeType: 1, nodeName: 'DIV', tagName: 'DIV', namespaceURI: 'http://www.w3.org/1999/xhtml', textContent: '',
  ownerDocument: document, addEventListener: quiet, removeEventListener: quiet,
});

// `renders` has what the hook returned in every render, the first one included.
export async function renderHook<T>(useHook: () => T, registry: ServiceRegistry) {
  Object.assign(globalThis, { window: { document, HTMLIFrameElement: class {} }, document, IS_REACT_ACT_ENVIRONMENT: true });
  const renders: T[] = [];
  function Probe() {
    renders.push(useHook());
    return null;
  }
  const root = createRoot(container() as unknown as Element);
  const rerender = () => act(async () => root.render(createElement(ServicesProvider, { registry, children: createElement(Probe) })));
  await rerender();
  return {
    renders,
    get current() { return renders[renders.length - 1]; },
    rerender,
    unmount: () => act(async () => root.unmount()),
  };
}

// A promise the test settles by hand, to answer in the order it wants.
export function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}
