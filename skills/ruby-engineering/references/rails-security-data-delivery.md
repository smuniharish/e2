# Rails security, data and delivery

Freshness: checked against the Rails Guides (security, Active Record querying, autoloading, migrations, upgrading), the Rails maintenance policy, Bundler command reference and Ruby release notes; last reviewed 2027-01. Rails 8.1 and 8.0 receive security fixes (8.0 until 2027-01-31, 8.1 until 2027-10-10); confirm current dates at https://rubyonrails.org/maintenance before advising.

## 1. Strong parameters and mass assignment
Rails raises `ActiveModel::ForbiddenAttributesError` when unpermitted `ActionController::Parameters` reach a model. Permit narrowly:
```ruby
# Rails 8.0+: params.expect validates shape and returns 400 for malformed input
def article_params
  params.expect(article: [:title, :body, tag_ids: []])
end

# Rails 7.x equivalent
def article_params
  params.require(:article).permit(:title, :body, tag_ids: [])
end
```
Review rules:
- Never permit `:role`, `:admin`, `:user_id`, `:account_id`, `:price` or ownership fields from user input; set them from the authenticated context (`current_user.articles.build(article_params)`).
- `permit!` disables the safety net; treat it as a finding unless the hash is not user-controlled.
- Nested attributes (`accepts_nested_attributes_for`) widen the attack surface: permit `:id` and `:_destroy` only when the nested records are scoped to the parent.
- Set `config.action_controller.action_on_unpermitted_parameters = :raise` in development and test to catch silent drops.

## 2. CSRF, sessions and redirects
- `ActionController::Base` enables `protect_from_forgery` by default; keep it. API-only controllers (`ActionController::API`) that authenticate with cookies need CSRF protection added back; token-authenticated APIs do not.
- `skip_forgery_protection` on a cookie-authenticated action is a finding unless the request is verified another way (for example a webhook signature).
- Include `csrf_meta_tags` in layouts; JavaScript clients send `X-CSRF-Token`.
- Cookie sessions are signed and encrypted but cannot be revoked server-side; call `reset_session` on login to prevent session fixation and keep session payloads small.
- `redirect_to params[:return_to]` is an open redirect. Rails can raise on redirects to other hosts (`config.action_controller.raise_on_open_redirects`; check the default for your `load_defaults` version) and `redirect_to ..., allow_other_host: true` should be used only with an allow-list.

## 3. Injection and output
| Risk | Unsafe | Safe |
|---|---|---|
| SQL | `where("name = '#{params[:q]}'")`, `order(params[:sort])` | `where(name: params[:q])`, `where("name = ?", q)`, allow-list for `order` columns |
| LIKE | `where("title LIKE '%#{q}%'")` | `where("title LIKE ?", "%#{Article.sanitize_sql_like(q)}%")` |
| HTML | `raw(user_text)`, `user_text.html_safe` | default ERB escaping, `sanitize` with an allow-list |
| Command | `` `convert #{path}` ``, `system("cmd #{arg}")` | `system("convert", path, out)` (array form, no shell) |
| Deserialisation | `Marshal.load(input)`, `YAML.load` on untrusted data (Psych 4 made `load` safe by default, but `unsafe_load` exists) | JSON, or `YAML.safe_load` with permitted classes |
| File access | `send_file params[:path]` | look up by ID; resolve and check the path stays under an allowed root |

Ruby 4.0 stopped `Kernel#open` and IO class methods from spawning processes when the path starts with `|`; still prefer `File.open` or `URI.open` explicitly on older Rubies.

## 4. Credentials and configuration
- `bin/rails credentials:edit --environment production` writes `config/credentials/production.yml.enc`; the key lives in `config/credentials/production.key` or `RAILS_MASTER_KEY`. Keep keys out of Git, images and CI logs.
- Access with `Rails.application.credentials.dig(:stripe, :secret_key)`; fail at boot when required values are missing (`credentials.fetch` or `require_master_key`).
- Extend `config.filter_parameters` for tokens, card data and personal data so they do not appear in logs and error trackers.
- Rotate by re-encrypting with a new key and redeploying; record who holds production keys.

## 5. Zeitwerk autoloading
- File names must match constants: `app/services/payment_gateway.rb` defines `PaymentGateway`; acronyms need inflections (`inflect.acronym "API"`).
- `bin/rails zeitwerk:check` eager-loads everything and reports mismatches; run it in CI because production eager-loads while development loads lazily.
- Do not `require` files under autoload paths; do not keep references to reloadable constants in initializers (wrap in `Rails.application.config.to_prepare`).
- `lib/` is added to autoload paths with `config.autoload_lib(ignore: %w[assets tasks])` in Rails 7.1+ defaults.

## 6. Active Record performance
N+1 detection and fixes:
```ruby
# N+1: one query for posts, one per post for author
Post.limit(50).each { |p| p.author.name }

Post.includes(:author).limit(50)             # preload or eager_load chosen by Rails
Post.preload(:comments)                      # always separate queries
Post.eager_load(:author).where(authors: { active: true }) # single JOIN query
```
- Enable `strict_loading` per model or per association (`has_many :comments, strict_loading: true`) or set `config.active_record.action_on_strict_loading_violation = :log` to find lazy loads.
- Batch large scans with `find_each`/`in_batches`; use `pluck` for columns and `exists?` for existence; add `counter_cache` for counts rendered in lists.
- Verify with query logs (`config.active_record.verbose_query_logs`), `EXPLAIN` (`relation.explain`) and the count of queries per request in tests.

Transactions and jobs:
- Keep external calls out of transactions; use `after_commit` for side effects. Rails 7.2 deferred Active Job enqueue until the transaction commits by default; Rails 8.0 deprecated the global `config.active_job.enqueue_after_transaction_commit` in favour of a per-job `self.enqueue_after_transaction_commit` setting, and later releases may change the default again, so check the behaviour for the exact Rails version when upgrading.
- Use `lock!`/`with_lock` or optimistic locking (`lock_version`) for read-modify-write on shared rows.

## 7. Migrations without downtime
Procedure for a column rename on a busy table:
1. Add the new column (nullable, no default rewrite on large tables where the database would rewrite).
2. Deploy code that writes both columns and reads the old one.
3. Backfill in batches (`in_batches(of: 1_000).update_all(...)`) from a job or script, not in the migration transaction.
4. Deploy code that reads the new column; then stop writing the old one and add it to `self.ignored_columns`.
5. Drop the old column in a later release.

Other rules:
- PostgreSQL indexes on large tables: `add_index ..., algorithm: :concurrently` with `disable_ddl_transaction!`.
- Add foreign keys with `validate: false`, then `validate_foreign_key` in a separate migration.
- Set `lock_timeout` and `statement_timeout` for migration sessions; the `strong_migrations` gem flags risky operations.
- Test `db:migrate` and `db:rollback` in CI against a realistic schema.

## 8. Bundler and supply chain
| Task | Command |
|---|---|
| Install exactly the lockfile in CI and production | `bundle config set --local frozen true` (or `BUNDLE_FROZEN=true`), then `bundle install` |
| Vendor into `vendor/bundle` with frozen | `bundle config set --local deployment true` |
| Add checksums to an existing lockfile | `bundle lock --add-checksums` |
| Add platforms for Linux deploys from macOS | `bundle lock --add-platform x86_64-linux aarch64-linux` |
| Update one gem conservatively | `bundle update --conservative gem_name` |
| Find advisories | `bundle exec bundler-audit check --update` (ruby-advisory-db) |

- Pin private gems to a dedicated `source "https://gems.example.com" do ... end` block to avoid dependency confusion.
- Review new gems for maintenance, licence, native extensions and install-time code before adding them.

## 9. Static analysis and types
- RuboCop: Rails 7.2+ apps ship `rubocop-rails-omakase`. Run `bundle exec rubocop` in CI; autocorrect safe cops with `-a`, review `-A` output carefully because unsafe corrections can change behaviour.
- Brakeman: `bundle exec brakeman --no-pager -q --format json`. Triage each warning by confidence; record false positives in `config/brakeman.ignore` with a note rather than disabling checks.
- Sorbet: `# typed:` sigils per file (`false`, `true`, `strict`), `sig` blocks checked statically and at runtime with `sorbet-runtime`; generate RBI files for gems with `tapioca`.
- RBS and Steep: signatures in `sig/*.rbs`; `steep check` type-checks; `rbs collection` fetches gem signatures.
- Adopt types at trust and module boundaries first; measure the false-positive rate before mandating strict levels.

## 10. Testing
- RSpec: request specs over controller specs; `let` for lazy setup; avoid `any_instance_of`; `aggregate_failures` for multi-assert examples.
- Minitest (Rails default): `ActiveSupport::TestCase`, fixtures, `parallelize(workers: :number_of_processors)`.
- Use transactional tests; system tests with Capybara for critical flows only.
- Assert on query counts for hot endpoints (for example with `assert_queries_count` in Rails 7.2+ test helpers).
- Run the suite with `-W:deprecated` (and `RUBYOPT=--enable-frozen-string-literal` as a probe) before Ruby upgrades.

## 11. Upgrade procedure
1. Move to the latest patch of the current Rails minor and clear all deprecation warnings.
2. Bump one minor version at a time; run `bin/rails app:update` and review each diff.
3. Keep `config.load_defaults` at the old version; enable new defaults one by one from `new_framework_defaults_X_Y.rb`.
4. For Ruby upgrades, read the release notes compatibility sections (for example Ruby 4.1 freezes all `Regexp` instances and the string from `Symbol#to_s`, makes `prism` and `tsort` bundled gems that must be in the Gemfile under Bundler, and deprecates `ruby2_keywords`).
5. Deploy behind a canary; compare error rates, p99 latency and RSS with the previous version.
