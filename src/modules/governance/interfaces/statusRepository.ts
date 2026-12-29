export interface StatusRepository {
  read(): Promise<unknown>;
}
