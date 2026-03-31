import os
import json
import psycopg2
from dotenv import load_dotenv

def sync_aggregated_stats():
    # Load environment variables
    load_dotenv(os.path.join(os.path.dirname(__file__), '../.env'))

    database_url = os.getenv("DATABASE_URL")
    if not database_url:
        print("Error: DATABASE_URL not found in .env file.")
        return

    conn = None
    try:
        # Connect to the PostgreSQL database
        conn = psycopg2.connect(database_url)
        cur = conn.cursor()

        # 1. Count all directories (rows in files table)
        cur.execute("SELECT COUNT(*) FROM files;")
        total_directories = cur.fetchone()[0]

        # 2. Count all files and calculate total storage used
        cur.execute("SELECT files FROM files;")
        files_data = cur.fetchall()

        total_files_uploaded = 0
        total_storage_used = 0

        for row in files_data:
            # row[0] is the jsonb column
            if row[0]:
                file_list = row[0] # Assuming it's already a Python list/dict from jsonb
                for file_detail in file_list:
                    total_files_uploaded += 1
                    total_storage_used += file_detail.get('size', 0)

        # 3. Count all users (rows in users table)
        cur.execute("SELECT COUNT(*) FROM users;")
        total_users = cur.fetchone()[0]

        # 4. Update or insert into aggregate_stats table
        # We assume the `id` for aggregate_stats is 1, as per migration
        cur.execute(
            """
            INSERT INTO aggregate_stats (id, total_directories, total_files_uploaded, total_storage_used, total_users, total_views, users_registered, updated_at)
            VALUES (1, %s, %s, %s, %s, 0, 0, NOW())
            ON CONFLICT (id) DO UPDATE SET
                total_directories = EXCLUDED.total_directories,
                total_files_uploaded = EXCLUDED.total_files_uploaded,
                total_storage_used = EXCLUDED.total_storage_used,
                total_users = EXCLUDED.total_users,
                total_views = 0,
                users_registered = 0,
                updated_at = NOW();
            """,
            (total_directories, total_files_uploaded, total_storage_used, total_users)
        )
        conn.commit()

        print("Aggregated stats synced successfully!")
        print(f"Total Directories: {total_directories}")
        print(f"Total Files Uploaded: {total_files_uploaded}")
        print(f"Total Storage Used: {total_storage_used} bytes")
        print(f"Total Users: {total_users}")

    except psycopg2.Error as e:
        print(f"Database error: {e}")
        if conn:
            conn.rollback()
    except Exception as e:
        print(f"An unexpected error occurred: {e}")
    finally:
        if conn:
            cur.close()
            conn.close()

if __name__ == "__main__":
    sync_aggregated_stats()


# INCLUDE EMPTY DIRECTORIES
# ^ upload started but not finished
