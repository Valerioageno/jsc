/**
 * Low lever runtime's console_log function.
 */
declare function console_log(...args: unknown[]): void;

export function log(...args: unknown[]): void {
	return console_log(...args);
}
