// The worker of the session talks to the page by `self.postMessage`: the tests that run its parts in node give it a `self` that keeps what it posts.
// Imported first by those tests - the module of the worker reads `self` as it loads.
export const posted: any[] = [];
(globalThis as any).self = { postMessage: (m: any) => posted.push(m), onmessage: null };
