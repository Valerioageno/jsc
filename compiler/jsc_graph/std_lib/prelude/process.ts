// For this first iteration, process is in the prelude library

declare function terminate(code: number): void;

export function exit(code: number): void {
  terminate(code);
}
