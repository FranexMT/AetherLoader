import { Hono } from 'hono';
import { drizzle } from 'drizzle-orm/d1';
import { eq, like, and, desc, sql } from 'drizzle-orm';
import { plugins, pluginVersions, reviews } from '../db/schema';
import type { Env } from '../types';
import { requireAuth } from '../middleware/auth';

const PAGE_SIZE = 20;

export const pluginsRouter = new Hono<{ Bindings: Env }>();

// GET /api/plugins — search/list plugins
pluginsRouter.get('/', async (c) => {
  const db = drizzle(c.env.DB);
  const query = c.req.query('q') ?? '';
  const category = c.req.query('category') ?? null;
  const page = Math.max(1, parseInt(c.req.query('page') ?? '1'));

  const conditions = [];
  if (query) conditions.push(like(plugins.name, `%${query}%`));
  if (category) conditions.push(eq(plugins.category, category));

  const where = conditions.length > 0 ? and(...conditions) : undefined;
  const offset = (page - 1) * PAGE_SIZE;

  const [rows, countRow] = await Promise.all([
    db
      .select()
      .from(plugins)
      .where(where)
      .orderBy(desc(plugins.downloadCount))
      .limit(PAGE_SIZE)
      .offset(offset),
    db
      .select({ count: sql<number>`count(*)` })
      .from(plugins)
      .where(where),
  ]);

  return c.json({
    plugins: rows,
    total: countRow[0]?.count ?? 0,
    page,
    pageSize: PAGE_SIZE,
  });
});

// GET /api/plugins/:id
pluginsRouter.get('/:id', async (c) => {
  const db = drizzle(c.env.DB);
  const id = c.req.param('id');

  const [plugin] = await db.select().from(plugins).where(eq(plugins.id, id));
  if (!plugin) return c.json({ error: 'Plugin not found' }, 404);

  const latestVersion = await db
    .select()
    .from(pluginVersions)
    .where(eq(pluginVersions.pluginId, id))
    .orderBy(desc(pluginVersions.publishedAt))
    .limit(1);

  const avgRating = await db
    .select({ avg: sql<number>`avg(rating)` })
    .from(reviews)
    .where(eq(reviews.pluginId, id));

  return c.json({
    ...plugin,
    latestVersion: latestVersion[0] ?? null,
    rating: avgRating[0]?.avg ?? null,
  });
});

// GET /api/plugins/:id/versions
pluginsRouter.get('/:id/versions', async (c) => {
  const db = drizzle(c.env.DB);
  const id = c.req.param('id');
  const versions = await db
    .select()
    .from(pluginVersions)
    .where(eq(pluginVersions.pluginId, id))
    .orderBy(desc(pluginVersions.publishedAt));

  return c.json(versions);
});

// GET /api/plugins/:id/download/:version — redirect to R2
pluginsRouter.get('/:id/download/:version', async (c) => {
  const db = drizzle(c.env.DB);
  const { id, version } = c.req.param();

  const [v] = await db
    .select()
    .from(pluginVersions)
    .where(and(eq(pluginVersions.pluginId, id), eq(pluginVersions.version, version)));

  if (!v) return c.json({ error: 'Version not found' }, 404);

  // Increment download count
  await db
    .update(plugins)
    .set({ downloadCount: sql`download_count + 1` })
    .where(eq(plugins.id, id));

  return c.redirect(v.bundleUrl);
});

// POST /api/plugins — register a new plugin (auth required)
pluginsRouter.post('/', requireAuth, async (c) => {
  const db = drizzle(c.env.DB);
  const user = c.get('user' as never) as { id: string };
  const body = await c.req.json<{
    id: string;
    name: string;
    description?: string;
    category?: string;
    license?: string;
    repositoryUrl?: string;
  }>();

  const now = new Date();
  await db.insert(plugins).values({
    id: body.id,
    name: body.name,
    description: body.description ?? null,
    authorId: user.id,
    category: body.category ?? null,
    license: body.license ?? null,
    repositoryUrl: body.repositoryUrl ?? null,
    downloadCount: 0,
    verified: false,
    createdAt: now,
    updatedAt: now,
  });

  return c.json({ id: body.id }, 201);
});

// POST /api/plugins/:id/versions — publish new version (auth required)
pluginsRouter.post('/:id/versions', requireAuth, async (c) => {
  const db = drizzle(c.env.DB);
  const id = c.req.param('id');

  const formData = await c.req.formData();
  const bundle = formData.get('bundle') as File | null;
  const version = formData.get('version') as string | null;
  const changelog = formData.get('changelog') as string | null;
  const manifestJson = formData.get('manifest') as string | null;

  if (!bundle || !version || !manifestJson) {
    return c.json({ error: 'bundle, version, and manifest are required' }, 400);
  }

  // Validate bundle size (<5MB)
  if (bundle.size > 5 * 1024 * 1024) {
    return c.json({ error: 'Bundle must be < 5MB' }, 400);
  }

  const manifest = JSON.parse(manifestJson);
  const bytes = await bundle.arrayBuffer();

  // Hash the bundle
  const hashBuf = await crypto.subtle.digest('SHA-256', bytes);
  const hash = Array.from(new Uint8Array(hashBuf))
    .map((b) => b.toString(16).padStart(2, '0'))
    .join('');

  // Upload to R2
  const key = `plugins/${id}/${version}/bundle.js`;
  await c.env.STORAGE.put(key, bytes, {
    httpMetadata: { contentType: 'application/javascript' },
    customMetadata: { hash, pluginId: id, version },
  });

  const bundleUrl = `https://storage.aetherloader.dev/${key}`;

  await db.insert(pluginVersions).values({
    pluginId: id,
    version,
    changelog: changelog ?? null,
    bundleUrl,
    bundleHash: hash,
    manifest,
    minLoaderVersion: manifest.minLoaderVersion ?? null,
    publishedAt: new Date(),
  });

  await db
    .update(plugins)
    .set({ updatedAt: new Date() })
    .where(eq(plugins.id, id));

  return c.json({ version, hash }, 201);
});

// GET /api/plugins/:id/reviews
pluginsRouter.get('/:id/reviews', async (c) => {
  const db = drizzle(c.env.DB);
  const id = c.req.param('id');
  const rows = await db.select().from(reviews).where(eq(reviews.pluginId, id));
  return c.json(rows);
});

// POST /api/plugins/:id/reviews
pluginsRouter.post('/:id/reviews', requireAuth, async (c) => {
  const db = drizzle(c.env.DB);
  const id = c.req.param('id');
  const user = c.get('user' as never) as { id: string };
  const body = await c.req.json<{ rating: number; comment?: string }>();

  if (body.rating < 1 || body.rating > 5) {
    return c.json({ error: 'Rating must be between 1 and 5' }, 400);
  }

  await db.insert(reviews).values({
    pluginId: id,
    userId: user.id,
    rating: body.rating,
    comment: body.comment ?? null,
    createdAt: new Date(),
  });

  return c.json({ ok: true }, 201);
});
