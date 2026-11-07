declare function gc_object_get_proto(obj: number): number;
declare function gc_alloc_object(proto: any): any;
declare function gc_get_global_object_proto(): any;
declare function gc_add_key_value_to_obj(obj: any, key: string, value: any): void;

export function getPrototypeOf(obj: number): number {
  return gc_object_get_proto(obj);
}

export function create(proto: number): number {
  return gc_alloc_object(proto);
}
