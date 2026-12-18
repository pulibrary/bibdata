# frozen_string_literal: true

module BibdataRs
  module Theses
    module Fetcher
      extend self

      ##
      # Get a json representation of all thesis collections and write it as JSON to
      # a cache file.
      def write_all_collections_to_cache
        BibdataRs::Theses.all_documents_as_solr(default_server, default_community, default_rest_limit, theses_cache_path)
      end

      private

        def env_config
          Rails.application.config_for Rails.root.join('config/dspace.yml')
        end

        def default_server
          env_config['server']
        end

        def default_community
          env_config['community']
        end

        def default_rest_limit
          env_config['rest_limit']
        end

        def theses_cache_path
          env_config['filepath'] || '/tmp/theses.json'
        end
    end
  end
end
