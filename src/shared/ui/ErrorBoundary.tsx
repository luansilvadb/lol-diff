// Catches an error thrown while drawing what is inside, so one broken part does not take the whole
// window with it (React removes the entire tree otherwise). A class: React has no hook for this.
// React itself writes the caught error to the console.
import { Component, type ReactNode } from 'react';

interface Props {
  // A new value draws the content again: another screen, another window, the next match data.
  resetKey: unknown;
  // What takes the content's place; nothing without it.
  fallback?: (error: unknown, retry: () => void) => ReactNode;
  onError?: (error: unknown) => void;
  children: ReactNode;
}

// Wrapped, so that a thrown undefined still counts as a failure.
interface State { failure: { error: unknown } | null }

export class ErrorBoundary extends Component<Props, State> {
  state: State = { failure: null };

  static getDerivedStateFromError(error: unknown): State {
    return { failure: { error } };
  }

  componentDidCatch(error: unknown) {
    this.props.onError?.(error);
  }

  // Only a failure already on screen is cleared: one thrown by this very change stays.
  componentDidUpdate(before: Props, was: State) {
    if (was.failure && this.state.failure && before.resetKey !== this.props.resetKey) this.retry();
  }

  private retry = () => this.setState({ failure: null });

  render() {
    const { failure } = this.state;
    if (!failure) return this.props.children;
    return this.props.fallback?.(failure.error, this.retry) ?? null;
  }
}
