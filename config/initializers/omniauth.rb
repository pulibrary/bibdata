Rails.application.config.middleware.use OmniAuth::Builder do
  provider :cas, host: 'fed.princeton.edu', url: 'https://fed.princeton.edu/cas'

  on_failure do |env|
    OmniauthCallbacksController.action(:failure).call(env)
  end
end
OmniAuth.config.logger = Rails.logger
