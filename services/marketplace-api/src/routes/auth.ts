import { Hono } from 'hono';
import { drizzle } from 'drizzle-orm/d1';
import { eq } from 'drizzle-orm';
import { users } from '../db/schema';
import type { Env } from '../types';
import { signJwt, verifyJwt } from '../services/jwt';

export const authRouter = new Hono<{ Bindings: Env }>();

// POST /api/auth/github — exchange GitHub OAuth code for JWT
authRouter.post('/github', async (c) => {
  const db = drizzle(c.env.DB);
  const { code } = await c.req.json<{ code: string }>();

  if (!code) return c.json({ error: 'code required' }, 400);

  // Exchange code for GitHub access token
  const tokenRes = await fetch('https://github.com/login/oauth/access_token', {
    method: 'POST',
    headers: {
      Accept: 'application/json',
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      client_id: c.env.GITHUB_CLIENT_ID,
      client_secret: c.env.GITHUB_CLIENT_SECRET,
      code,
    }),
  });

  const tokenData = (await tokenRes.json()) as { access_token?: string; error?: string };
  if (!tokenData.access_token) {
    return c.json({ error: tokenData.error ?? 'GitHub auth failed' }, 400);
  }

  // Get GitHub user profile
  const profileRes = await fetch('https://api.github.com/user', {
    headers: {
      Authorization: `Bearer ${tokenData.access_token}`,
      'User-Agent': 'AetherLoader-Marketplace',
    },
  });

  const profile = (await profileRes.json()) as {
    id: number;
    login: string;
    avatar_url: string;
  };

  const userId = String(profile.id);
  const now = new Date();

  // Upsert user
  const [existing] = await db.select().from(users).where(eq(users.id, userId));
  if (existing) {
    await db
      .update(users)
      .set({ username: profile.login, avatarUrl: profile.avatar_url })
      .where(eq(users.id, userId));
  } else {
    await db.insert(users).values({
      id: userId,
      username: profile.login,
      avatarUrl: profile.avatar_url,
      createdAt: now,
    });
  }

  const jwt = await signJwt({ sub: userId, username: profile.login }, c.env.JWT_SECRET);
  return c.json({ token: jwt, username: profile.login, avatarUrl: profile.avatar_url });
});

// GET /api/user/me
authRouter.get('/me', async (c) => {
  const db = drizzle(c.env.DB);
  const authHeader = c.req.header('Authorization');
  if (!authHeader?.startsWith('Bearer ')) return c.json({ error: 'Unauthorized' }, 401);

  const token = authHeader.slice(7);
  const payload = await verifyJwt(token, c.env.JWT_SECRET);
  if (!payload) return c.json({ error: 'Invalid token' }, 401);

  const [user] = await db.select().from(users).where(eq(users.id, payload.sub as string));
  if (!user) return c.json({ error: 'User not found' }, 404);

  return c.json(user);
});
