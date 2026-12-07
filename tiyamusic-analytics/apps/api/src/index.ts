import { Hono } from 'hono';
import { cors } from 'hono/cors';
import type { Env } from './types';
import { LiveSessionHub } from './durable/LiveSessionHub';
import { runScheduledAggregation } from './lib/cron';
import { sessionRoutes } from './routes/session';
import { eventsRoutes } from './routes/events';
import { recordApiError, runtimeMetrics, statsRoutes } from './routes/stats';
import { adminRoutes } from './routes/admin';

export { LiveSessionHub };

const MAX_BODY_BYTES = 16 * 1024; // 16 KB

function parseAllowedOrigins(env: Env): Set<string> {
  const raw = env.ALLOWED_ORIGINS || 'https://tiyamusic.pages.dev';
  return new Set(
    raw
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean)
  );
}

export function createApp(): Hono<{ Bindings: Env }> {
  const app = new Hono<{ Bindings: Env }>();

  // Request counter + security headers
  app.use('*', async (c, next) => {
    // Do not count health checks or admin dashboard polling in public error/request metrics
    const path = c.req.path;
    if (!path.startsWith('/api/stats/health') && !path.startsWith('/api/admin/')) {
      runtimeMetrics.totalRequests += 1;
    }

    // Request body size guard for mutating requests
    if (c.req.method === 'POST' || c.req.method === 'PUT' || c.req.method === 'PATCH') {
      const contentLength = Number(c.req.header('Content-Length') ?? 0);
      if (Number.isFinite(contentLength) && contentLength > MAX_BODY_BYTES) {
        return c.json({ error: 'Payload too large' }, 413);
      }
    }

    await next();

    c.header('X-Content-Type-Options', 'nosniff');
    c.header('X-Frame-Options', 'DENY');
    c.header('Referrer-Policy', 'strict-origin-when-cross-origin');
    c.header('Permissions-Policy', 'geolocation=(), microphone=(), camera=()');
    c.header('Cache-Control', 'no-store');
  });

  // Strict CORS restricted to authorized TiyaMusic origins
  app.use(
    '/api/*',
    cors({
      origin: (origin, c) => {
        if (!origin) return '';
        const allowed = parseAllowedOrigins(c.env);
        return allowed.has(origin) ? origin : '';
      },
      allowMethods: ['GET', 'POST', 'PUT', 'OPTIONS'],
      allowHeaders: ['Content-Type', 'X-CSRF-Token'],
      credentials: true,
      maxAge: 86400,
    })
  );

  app.get('/', (c) =>
    c.json({
      service: 'TiyaMusic Analytics API',
      status: 'ok',
      docs: '/api/stats/health',
    })
  );

  app.route('/api/v1/session', sessionRoutes);
  app.route('/api/v1/events', eventsRoutes);
  app.route('/api/stats', statsRoutes);
  app.route('/api/admin', adminRoutes);

  app.notFound((c) => c.json({ error: 'Not found' }, 404));

  app.onError((err, c) => {
    recordApiError(c.req.path, err.message);
    return c.json({ error: 'Internal server error' }, 500);
  });

  return app;
}

const app = createApp();

export default {
  fetch: app.fetch,
  async scheduled(_event: ScheduledEvent, env: Env, ctx: ExecutionContext): Promise<void> {
    ctx.waitUntil(runScheduledAggregation(env));
  },
};
