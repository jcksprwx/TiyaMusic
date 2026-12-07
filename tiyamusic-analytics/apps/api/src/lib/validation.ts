import {
  isValidEventType,
  isValidPlatform,
  type EventType,
  type Platform,
} from '@tiyamusic/analytics-shared';

const SESSION_ID_RE = /^[a-zA-Z0-9_-]{16,128}$/;
const APP_VERSION_RE = /^[a-zA-Z0-9._+-]{1,32}$/;

export interface RegisterSessionInput {
  sessionId?: string;
  platform: Platform;
  appVersion: string;
  isTest: boolean;
}

export interface HeartbeatInput {
  sessionId: string;
  platform?: Platform;
  appVersion?: string;
}

export interface EndSessionInput {
  sessionId: string;
}

export interface EventInput {
  sessionId: string;
  eventType: EventType;
  platform: Platform;
  appVersion: string;
  isTest: boolean;
}

export class ValidationError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ValidationError';
  }
}

export function validateSessionId(value: unknown): string {
  if (typeof value !== 'string' || !SESSION_ID_RE.test(value)) {
    throw new ValidationError('Invalid sessionId: must be 16-128 alphanumeric/hyphen/underscore characters.');
  }
  return value;
}

export function validateAppVersion(value: unknown): string {
  if (typeof value !== 'string' || !APP_VERSION_RE.test(value.trim())) {
    throw new ValidationError('Invalid appVersion: must be 1-32 valid version characters.');
  }
  return value.trim();
}

export function validatePlatform(value: unknown): Platform {
  if (!isValidPlatform(value)) {
    throw new ValidationError('Invalid platform: must be windows, android, or web.');
  }
  return value;
}

export function validateRegisterInput(body: unknown): RegisterSessionInput {
  if (!body || typeof body !== 'object') {
    throw new ValidationError('Request body must be a JSON object.');
  }
  const obj = body as Record<string, unknown>;
  const platform = validatePlatform(obj.platform);
  const appVersion = validateAppVersion(obj.appVersion ?? obj.app_version);
  const sessionId = obj.sessionId !== undefined
    ? validateSessionId(obj.sessionId)
    : obj.session_id !== undefined
      ? validateSessionId(obj.session_id)
      : undefined;
  const isTest = obj.isTest === true || obj.is_test === true;
  return { sessionId, platform, appVersion, isTest };
}

export function validateHeartbeatInput(body: unknown): HeartbeatInput {
  if (!body || typeof body !== 'object') {
    throw new ValidationError('Request body must be a JSON object.');
  }
  const obj = body as Record<string, unknown>;
  const sessionId = validateSessionId(obj.sessionId ?? obj.session_id);
  const platform = obj.platform !== undefined ? validatePlatform(obj.platform) : undefined;
  const rawVer = obj.appVersion ?? obj.app_version;
  const appVersion = rawVer !== undefined ? validateAppVersion(rawVer) : undefined;
  return { sessionId, platform, appVersion };
}

export function validateEndInput(body: unknown): EndSessionInput {
  if (!body || typeof body !== 'object') {
    throw new ValidationError('Request body must be a JSON object.');
  }
  const obj = body as Record<string, unknown>;
  const sessionId = validateSessionId(obj.sessionId ?? obj.session_id);
  return { sessionId };
}

export function validateEventInput(body: unknown): EventInput {
  if (!body || typeof body !== 'object') {
    throw new ValidationError('Request body must be a JSON object.');
  }
  const obj = body as Record<string, unknown>;
  const sessionId = validateSessionId(obj.sessionId ?? obj.session_id);
  const rawType = obj.eventType ?? obj.event_type;
  if (!isValidEventType(rawType)) {
    throw new ValidationError('Invalid eventType: event is not in the allowed anonymous event list.');
  }
  const platform = validatePlatform(obj.platform);
  const appVersion = validateAppVersion(obj.appVersion ?? obj.app_version);
  const isTest = obj.isTest === true || obj.is_test === true;
  return { sessionId, eventType: rawType, platform, appVersion, isTest };
}
