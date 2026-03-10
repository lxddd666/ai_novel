-- Novel AI Platform Database Schema

CREATE DATABASE IF NOT EXISTS novel_ai DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

USE novel_ai;

-- User table
CREATE TABLE IF NOT EXISTS user (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    email VARCHAR(100) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- AI Configuration table
CREATE TABLE IF NOT EXISTS ai_config (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    user_id BIGINT UNSIGNED NOT NULL,
    name VARCHAR(50) NOT NULL,
    provider VARCHAR(20) NOT NULL,
    api_key TEXT NOT NULL,
    base_url VARCHAR(255) DEFAULT '',
    is_enabled TINYINT(1) DEFAULT 0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Novel table
CREATE TABLE IF NOT EXISTS novel (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    user_id BIGINT UNSIGNED NOT NULL,
    title VARCHAR(100) NOT NULL,
    description TEXT,
    settings JSON,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Chapter table
CREATE TABLE IF NOT EXISTS chapter (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    novel_id BIGINT UNSIGNED NOT NULL,
    chapter_number INT NOT NULL,
    title VARCHAR(100) NOT NULL,
    content LONGTEXT,
    outline_id BIGINT UNSIGNED,
    status TINYINT DEFAULT 0,
    word_count INT DEFAULT 0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (novel_id) REFERENCES novel(id) ON DELETE CASCADE,
    FOREIGN KEY (outline_id) REFERENCES outline(id) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Character table
CREATE TABLE IF NOT EXISTS `character` (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    novel_id BIGINT UNSIGNED NOT NULL,
    name VARCHAR(50) NOT NULL,
    avatar_url VARCHAR(500),
    personality TEXT,
    background TEXT,
    relation_to_main VARCHAR(50),
    current_location VARCHAR(100),
    is_dead TINYINT(1) DEFAULT 0,
    has_future_plot TINYINT(1) DEFAULT 0,
    character_arc JSON,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (novel_id) REFERENCES novel(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Item table
CREATE TABLE IF NOT EXISTS item (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    novel_id BIGINT UNSIGNED NOT NULL,
    name VARCHAR(100) NOT NULL,
    description TEXT,
    image_url VARCHAR(500),
    category VARCHAR(20),
    function_desc TEXT,
    current_holder BIGINT UNSIGNED,
    current_location VARCHAR(100),
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (novel_id) REFERENCES novel(id) ON DELETE CASCADE,
    FOREIGN KEY (current_holder) REFERENCES `character`(id) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Character-Item relationship table
CREATE TABLE IF NOT EXISTS character_item (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    character_id BIGINT UNSIGNED NOT NULL,
    item_id BIGINT UNSIGNED NOT NULL,
    obtain_chapter INT,
    obtain_way TEXT,
    is_lost TINYINT(1) DEFAULT 0,
    lost_chapter INT,
    lost_way TEXT,
    status TINYINT DEFAULT 1,
    FOREIGN KEY (character_id) REFERENCES `character`(id) ON DELETE CASCADE,
    FOREIGN KEY (item_id) REFERENCES item(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Item history table
CREATE TABLE IF NOT EXISTS item_history (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    item_id BIGINT UNSIGNED NOT NULL,
    chapter_id BIGINT UNSIGNED,
    from_character_id BIGINT UNSIGNED,
    to_character_id BIGINT UNSIGNED,
    action_type VARCHAR(20),
    description TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (item_id) REFERENCES item(id) ON DELETE CASCADE,
    FOREIGN KEY (chapter_id) REFERENCES chapter(id) ON DELETE SET NULL,
    FOREIGN KEY (from_character_id) REFERENCES `character`(id) ON DELETE SET NULL,
    FOREIGN KEY (to_character_id) REFERENCES `character`(id) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Outline table
CREATE TABLE IF NOT EXISTS outline (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    novel_id BIGINT UNSIGNED NOT NULL,
    chapter_id BIGINT UNSIGNED,
    title VARCHAR(100),
    map_name VARCHAR(100),
    summary TEXT,
    plot_points JSON,
    turning_point TEXT,
    characters_involved JSON,
    items_involved JSON,
    character_growth TEXT,
    status TINYINT DEFAULT 0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (novel_id) REFERENCES novel(id) ON DELETE CASCADE,
    FOREIGN KEY (chapter_id) REFERENCES chapter(id) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Plot hole table
CREATE TABLE IF NOT EXISTS plot_hole (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    outline_id BIGINT UNSIGNED NOT NULL,
    title VARCHAR(100) NOT NULL,
    description TEXT,
    status TINYINT DEFAULT 0,
    filled_at DATETIME,
    related_outline_id BIGINT UNSIGNED,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (outline_id) REFERENCES outline(id) ON DELETE CASCADE,
    FOREIGN KEY (related_outline_id) REFERENCES outline(id) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
