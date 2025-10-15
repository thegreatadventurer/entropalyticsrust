use sqlx::PgPool;
use anyhow::Result;

pub async fn create_pool(database_url: &str) -> Result<PgPool> {
    let pool = PgPool::connect(database_url).await?;
    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> Result<()> {
    // Create extension for UUID generation
    sqlx::query("CREATE EXTENSION IF NOT EXISTS \"uuid-ossp\"")
        .execute(pool)
        .await?;
    
    // Create societies table first (referenced by players)
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS societies (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            name VARCHAR(255) UNIQUE NOT NULL,
            description TEXT,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            share_to_community BOOLEAN DEFAULT true
        )
    "#)
    .execute(pool)
    .await?;
    
    // Create players table
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS players (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            username VARCHAR(255) UNIQUE NOT NULL,
            email VARCHAR(255) UNIQUE NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            society_id UUID REFERENCES societies(id),
            share_to_community BOOLEAN DEFAULT true
        )
    "#)
    .execute(pool)
    .await?;
    
    // Create items table
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS items (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            name VARCHAR(255) NOT NULL,
            description TEXT,
            category VARCHAR(100) NOT NULL,
            subcategory VARCHAR(100),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
    "#)
    .execute(pool)
    .await?;
    
    // Create chat logs table
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS chat_logs (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            player_id UUID NOT NULL REFERENCES players(id) ON DELETE CASCADE,
            timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
            channel VARCHAR(50) NOT NULL,
            sender VARCHAR(255) NOT NULL,
            message TEXT NOT NULL,
            raw_line TEXT NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
    "#)
    .execute(pool)
    .await?;
    
    // Create player items table
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS player_items (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            player_id UUID NOT NULL REFERENCES players(id) ON DELETE CASCADE,
            item_id UUID NOT NULL REFERENCES items(id) ON DELETE CASCADE,
            quantity INTEGER NOT NULL DEFAULT 0,
            last_seen TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            source VARCHAR(50) NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            UNIQUE(player_id, item_id)
        )
    "#)
    .execute(pool)
    .await?;
    
    // Create mining sessions table
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS mining_sessions (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            player_id UUID NOT NULL REFERENCES players(id) ON DELETE CASCADE,
            start_time TIMESTAMP WITH TIME ZONE NOT NULL,
            end_time TIMESTAMP WITH TIME ZONE,
            location VARCHAR(255),
            total_cost DECIMAL(15,2),
            total_return DECIMAL(15,2),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
    "#)
    .execute(pool)
    .await?;
    
    // Create mining claims table
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS mining_claims (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            session_id UUID NOT NULL REFERENCES mining_sessions(id) ON DELETE CASCADE,
            timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
            resource_name VARCHAR(255) NOT NULL,
            quantity INTEGER NOT NULL,
            value DECIMAL(15,2) NOT NULL,
            depth INTEGER,
            coordinates VARCHAR(100),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
    "#)
    .execute(pool)
    .await?;
    
    // Create monitoring settings table
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS monitoring_settings (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            player_id UUID NOT NULL REFERENCES players(id) ON DELETE CASCADE,
            chat_monitoring_enabled BOOLEAN DEFAULT false,
            ocr_monitoring_enabled BOOLEAN DEFAULT false,
            account_items_monitoring_enabled BOOLEAN DEFAULT false,
            log_file_path VARCHAR(500),
            entropia_window_title VARCHAR(255),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            UNIQUE(player_id)
        )
    "#)
    .execute(pool)
    .await?;
    
    // Create indexes
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_chat_logs_player_timestamp ON chat_logs(player_id, timestamp DESC)")
        .execute(pool)
        .await?;
    
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_chat_logs_timestamp ON chat_logs(timestamp DESC)")
        .execute(pool)
        .await?;
    
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_chat_logs_channel ON chat_logs(channel)")
        .execute(pool)
        .await?;
    
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_player_items_player ON player_items(player_id)")
        .execute(pool)
        .await?;
    
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_player_items_item ON player_items(item_id)")
        .execute(pool)
        .await?;
    
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_mining_sessions_player ON mining_sessions(player_id)")
        .execute(pool)
        .await?;
    
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_mining_claims_session ON mining_claims(session_id)")
        .execute(pool)
        .await?;
    
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_items_category ON items(category)")
        .execute(pool)
        .await?;
    
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_items_name ON items(name)")
        .execute(pool)
        .await?;
    
    // Create updated_at trigger function
    sqlx::query(r#"
        CREATE OR REPLACE FUNCTION update_updated_at_column()
        RETURNS TRIGGER AS $$
        BEGIN
            NEW.updated_at = NOW();
            RETURN NEW;
        END;
        $$ language 'plpgsql'
    "#)
    .execute(pool)
    .await?;
    
    // Create triggers (drop first if they exist)
    sqlx::query("DROP TRIGGER IF EXISTS update_players_updated_at ON players")
        .execute(pool)
        .await?;
    sqlx::query("CREATE TRIGGER update_players_updated_at BEFORE UPDATE ON players FOR EACH ROW EXECUTE FUNCTION update_updated_at_column()")
        .execute(pool)
        .await?;
    
    sqlx::query("DROP TRIGGER IF EXISTS update_items_updated_at ON items")
        .execute(pool)
        .await?;
    sqlx::query("CREATE TRIGGER update_items_updated_at BEFORE UPDATE ON items FOR EACH ROW EXECUTE FUNCTION update_updated_at_column()")
        .execute(pool)
        .await?;
    
    sqlx::query("DROP TRIGGER IF EXISTS update_player_items_updated_at ON player_items")
        .execute(pool)
        .await?;
    sqlx::query("CREATE TRIGGER update_player_items_updated_at BEFORE UPDATE ON player_items FOR EACH ROW EXECUTE FUNCTION update_updated_at_column()")
        .execute(pool)
        .await?;
    
    sqlx::query("DROP TRIGGER IF EXISTS update_monitoring_settings_updated_at ON monitoring_settings")
        .execute(pool)
        .await?;
    sqlx::query("CREATE TRIGGER update_monitoring_settings_updated_at BEFORE UPDATE ON monitoring_settings FOR EACH ROW EXECUTE FUNCTION update_updated_at_column()")
        .execute(pool)
        .await?;
    
    Ok(())
}