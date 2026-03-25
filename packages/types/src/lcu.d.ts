/**
 * League Client Update (LCU) API.
 * Provides access to the League of Legends client's internal REST API
 * and real-time event stream via WebSocket.
 */
export interface LcuAPI {
  /**
   * Make an HTTP request to the LCU REST API.
   * @param method HTTP method (GET, POST, PUT, PATCH, DELETE)
   * @param endpoint LCU API endpoint (e.g., '/lol-summoner/v1/current-summoner')
   * @param body Optional request body for POST/PUT/PATCH
   */
  request<T = unknown>(
    method: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE',
    endpoint: string,
    body?: unknown,
  ): Promise<T>;

  /**
   * Subscribe to LCU WebSocket events.
   * @param eventPath The event path to subscribe to (e.g., '/lol-champ-select/v1/session')
   * @param listener Called when the event fires
   * @returns Unsubscribe function
   */
  subscribe<T = unknown>(
    eventPath: string,
    listener: LcuEventListener<T>,
  ): Unsubscribe;

  /** Fired when connection to the LCU is established. */
  onConnect(listener: () => void): Unsubscribe;

  /** Fired when connection to the LCU is lost. */
  onDisconnect(listener: () => void): Unsubscribe;

  /** Whether the LCU is currently connected. */
  readonly isConnected: boolean;
}

export interface LcuEvent<T = unknown> {
  eventType: 'Create' | 'Update' | 'Delete';
  uri: string;
  data: T;
}

export type LcuEventListener<T = unknown> = (event: LcuEvent<T>) => void;
export type Unsubscribe = () => void;

// ── Common LCU Data Types ────────────────────────────────────────────────────

export interface LcuSummoner {
  accountId: number;
  displayName: string;
  internalName: string;
  profileIconId: number;
  puuid: string;
  summonerId: number;
  summonerLevel: number;
}

export interface LcuGameflowSession {
  gameData: {
    gameId: number;
    queue: { id: number; name: string };
    teamOne: LcuParticipant[];
    teamTwo: LcuParticipant[];
  };
  phase: LcuGameflowPhase;
}

export type LcuGameflowPhase =
  | 'None'
  | 'Lobby'
  | 'Matchmaking'
  | 'CheckedIntoTournament'
  | 'ReadyCheck'
  | 'ChampSelect'
  | 'GameStart'
  | 'FailedToLaunch'
  | 'InProgress'
  | 'Reconnect'
  | 'WaitingForStats'
  | 'PreEndOfGame'
  | 'EndOfGame'
  | 'TerminatedInError';

export interface LcuParticipant {
  championId: number;
  selectedPosition: string;
  spell1Id: number;
  spell2Id: number;
  summonerId: number;
  teamId: number;
}

export interface LcuChampSelectSession {
  actions: LcuChampSelectAction[][];
  localPlayerCellId: number;
  myTeam: LcuChampSelectPlayer[];
  theirTeam: LcuChampSelectPlayer[];
  timer: {
    phase: string;
    timeLeftInPhase: number;
  };
}

export interface LcuChampSelectPlayer {
  assignedPosition: string;
  cellId: number;
  championId: number;
  summonerId: number;
  teamId: number;
}

export interface LcuChampSelectAction {
  actorCellId: number;
  championId: number;
  completed: boolean;
  id: number;
  isAllyAction: boolean;
  type: 'ban' | 'pick' | 'ten_bans_reveal';
}
