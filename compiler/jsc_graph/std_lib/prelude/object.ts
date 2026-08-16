declare function gc_object_get_proto(obj: number): number;
declare function gc_alloc_object(proto: number): number;

export function getPrototypeOf(obj: number): number {
  return gc_object_get_proto(obj);
}

export function create(proto: number): number {
  return gc_alloc_object(proto);
}
