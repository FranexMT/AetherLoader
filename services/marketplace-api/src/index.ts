import { Hono } from 'hono';
import { cors } from 'hono/cors';
import { prettyJSON } from 'hono/pretty-json';
import { rateLimiter } from 'hono-rate-limiter';
import { pluginsRouter } from './routes/plugins';
import { authRouter } from './routes/auth';
import type { Env } from './types';

const app = new Hono<{ Bindings: Env }>();

// Global middleware
app.use(
  '*',
  cors({
    origin: ['https://aetherloader.dev', 'http://localhost:1420'],
    allowMethods: ['GET', 'POST', 'DELETE'],
    allowHeaders: ['Content-Type', 'Authorization'],
  }),
);
app.use('*', prettyJSON());

// Routes
app.route('/api/plugins', pluginsRouter);
app.route('/api/auth', authRouter);

// Health check
app.get('/health', (c) => c.json({ ok: true, timestamp: Date.now() }));

// 404
app.notFound((c) => c.json({ error: 'Not found' }, 404));

// Error handler
app.onError((err, c) => {
  console.error(err);
  return c.json({ error: 'Internal server error' }, 500);
});

export default app;
