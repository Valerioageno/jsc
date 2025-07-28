/**
 * Low lever runtime's console_log function.
 */
declare function console_log(...args: any[]): void;

export function log(args: any[]): void {
	return console_log(...args);
}
