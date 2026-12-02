/** Stop a hidden pane's local wait and tell the bridge which call to drop. */
export async function whileObserved<T>(
  pending: Promise<T>,
  signal: AbortSignal | undefined,
  release: () => void,
): Promise<T> {
  if (signal === undefined) return pending;

  let abort: (() => void) | undefined;
  const stopped = new Promise<never>((_resolve, reject) => {
    abort = () => {
      release();
      reject(new DOMException("The file observation stopped", "AbortError"));
    };
    if (signal.aborted) abort();
    else signal.addEventListener("abort", abort, { once: true });
  });
  try {
    return await Promise.race([pending, stopped]);
  } finally {
    if (abort !== undefined) signal.removeEventListener("abort", abort);
  }
}
