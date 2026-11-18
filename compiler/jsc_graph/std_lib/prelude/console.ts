/**
 * Low lever runtime's console_log function.
 */
declare function console_log(arg: any): void;

export function log(arg: any): void {
  console_log(arg);
}
