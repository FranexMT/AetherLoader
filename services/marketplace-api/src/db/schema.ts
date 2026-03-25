import { integer, sqliteTable, text, uniqueIndex } from 'drizzle-orm/sqlite-core';

export const users = sqliteTable('users', {
  id: text('id').primaryKey(), // GitHub user ID
  username: text('username').notNull(),
  avatarUrl: text('avatar_url'),
  createdAt: integer('created_at', { mode: 'timestamp' }).notNull(),
});

export const plugins = sqliteTable('plugins', {
  id: text('id').primaryKey(), // "com.author.plugin-name"
  name: text('name').notNull(),
  description: text('description'),
  authorId: text('author_id').references(() => users.id),
  category: text('category'), // "utility", "theme", "champion-tools", etc.
  license: text('license'),
  repositoryUrl: text('repository_url'),
  downloadCount: integer('download_count').default(0).notNull(),
  verified: integer('verified', { mode: 'boolean' }).default(false).notNull(),
  createdAt: integer('created_at', { mode: 'timestamp' }).notNull(),
  updatedAt: integer('updated_at', { mode: 'timestamp' }).notNull(),
});

export const pluginVersions = sqliteTable(
  'plugin_versions',
  {
    id: integer('id').primaryKey({ autoIncrement: true }),
    pluginId: text('plugin_id')
      .notNull()
      .references(() => plugins.id),
    version: text('version').notNull(), // semver
    changelog: text('changelog'),
    bundleUrl: text('bundle_url').notNull(), // R2 URL
    bundleHash: text('bundle_hash').notNull(), // SHA-256
    manifest: text('manifest', { mode: 'json' }).notNull(),
    minLoaderVersion: text('min_loader_version'),
    publishedAt: integer('published_at', { mode: 'timestamp' }).notNull(),
  },
  (t) => ({
    uniqueVersion: uniqueIndex('plugin_version_unique').on(t.pluginId, t.version),
  }),
);

export const reviews = sqliteTable('reviews', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  pluginId: text('plugin_id')
    .notNull()
    .references(() => plugins.id),
  userId: text('user_id')
    .notNull()
    .references(() => users.id),
  rating: integer('rating').notNull(), // 1-5
  comment: text('comment'),
  createdAt: integer('created_at', { mode: 'timestamp' }).notNull(),
});
